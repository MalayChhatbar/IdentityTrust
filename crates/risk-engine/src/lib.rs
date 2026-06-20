use chrono::{DateTime, Timelike, Utc};
use common::{
    BehavioralSignals, Decision, EventType, GeoPoint, RiskAssessment, RiskFactor, SignalEvent,
};
use dashmap::DashMap;

#[derive(Debug, Clone)]
struct EwmStats {
    mean: f32,
    variance: f32,
    initialized: bool,
}

impl Default for EwmStats {
    fn default() -> Self {
        Self {
            mean: 0.0,
            variance: 1.0,
            initialized: false,
        }
    }
}

impl EwmStats {
    fn observe(&mut self, value: f32) {
        const ALPHA: f32 = 0.18;
        if !self.initialized {
            self.mean = value;
            self.variance = 1.0;
            self.initialized = true;
            return;
        }

        let delta = value - self.mean;
        self.mean += ALPHA * delta;
        self.variance = ((1.0 - ALPHA) * (self.variance + ALPHA * delta * delta)).max(1.0);
    }

    fn z_score(&self, value: f32) -> f32 {
        if !self.initialized {
            return 0.0;
        }
        ((value - self.mean).abs() / self.variance.sqrt()).min(10.0)
    }
}

#[derive(Debug, Clone, Default)]
struct UserBaseline {
    known_devices: Vec<String>,
    last_geo: Option<GeoPoint>,
    last_seen: Option<DateTime<Utc>>,
    login_hour: EwmStats,
    key_interval: EwmStats,
    mouse_velocity: EwmStats,
    action_count: EwmStats,
}

impl UserBaseline {
    fn update(&mut self, event: &SignalEvent) {
        if !self
            .known_devices
            .iter()
            .any(|device| device == &event.device_fingerprint)
        {
            self.known_devices.push(event.device_fingerprint.clone());
            if self.known_devices.len() > 5 {
                self.known_devices.remove(0);
            }
        }

        self.login_hour.observe(hour_of_day(event.timestamp));

        if let Some(behavioral) = &event.behavioral {
            self.key_interval.observe(behavioral.mean_key_interval_ms);
            self.mouse_velocity.observe(behavioral.mouse_velocity_px_s);
            self.action_count.observe(behavioral.action_count as f32);
        }

        if let Some(geo) = event.geo {
            self.last_geo = Some(geo);
        }
        self.last_seen = Some(event.timestamp);
    }
}

#[derive(Debug, Default)]
pub struct RiskEngine {
    baselines: DashMap<String, UserBaseline>,
}

impl RiskEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn assess(&self, event: &SignalEvent) -> RiskAssessment {
        let baseline = self
            .baselines
            .get(&event.user_id)
            .map(|entry| entry.value().clone())
            .unwrap_or_default();

        let factors = evaluate_rules(event, &baseline);
        let score = aggregate_score(&factors);
        let decision = decide(score, &factors);

        self.baselines
            .entry(event.user_id.clone())
            .or_default()
            .update(event);

        RiskAssessment {
            event_id: event.event_id,
            user_id: event.user_id.clone(),
            channel: event.channel,
            event_type: event.event_type,
            score,
            decision,
            contributing_factors: factors,
            assessed_at: Utc::now(),
        }
    }
}

fn evaluate_rules(event: &SignalEvent, baseline: &UserBaseline) -> Vec<RiskFactor> {
    vec![
        new_device(event, baseline),
        impossible_travel(event, baseline),
        recovery_after_failed_logins(event),
        privileged_action_after_failed_logins(event),
        off_hours_privileged_access(event, baseline),
        behavioral_deviation(event.behavioral.as_ref(), baseline),
        high_value_new_channel(event, baseline),
    ]
}

fn new_device(event: &SignalEvent, baseline: &UserBaseline) -> RiskFactor {
    let seen_before = baseline
        .known_devices
        .iter()
        .any(|device| device == &event.device_fingerprint);
    factor(
        "new_device",
        "Device fingerprint has not been observed for this identity.",
        25.0,
        !seen_before && !baseline.known_devices.is_empty(),
        false,
    )
}

fn impossible_travel(event: &SignalEvent, baseline: &UserBaseline) -> RiskFactor {
    let triggered = match (event.geo, baseline.last_geo, baseline.last_seen) {
        (Some(current), Some(previous), Some(last_seen)) => {
            let hours = (event.timestamp - last_seen).num_minutes().max(1) as f64 / 60.0;
            let kmh = haversine_km(previous, current) / hours;
            kmh > 900.0
        }
        _ => false,
    };

    factor(
        "geo_jump",
        "Location changed faster than plausible travel speed.",
        30.0,
        triggered,
        false,
    )
}

fn recovery_after_failed_logins(event: &SignalEvent) -> RiskFactor {
    let triggered =
        event.event_type == EventType::AccountRecovery && event.failed_login_count_10m >= 3;
    factor(
        "recovery_after_failed_logins",
        "Account recovery followed repeated login failures.",
        35.0,
        triggered,
        false,
    )
}

fn privileged_action_after_failed_logins(event: &SignalEvent) -> RiskFactor {
    let triggered =
        event.event_type == EventType::PrivilegedAction && event.failed_login_count_10m >= 3;
    factor(
        "privileged_action_after_failed_logins",
        "Privileged action was attempted after repeated authentication failures.",
        45.0,
        triggered,
        true,
    )
}

fn off_hours_privileged_access(event: &SignalEvent, baseline: &UserBaseline) -> RiskFactor {
    let triggered = event.event_type == EventType::PrivilegedAction
        && baseline.login_hour.initialized
        && baseline.login_hour.z_score(hour_of_day(event.timestamp)) > 2.0;
    factor(
        "off_hours_privileged_access",
        "Privileged access occurred outside the user's normal access window.",
        30.0,
        triggered,
        true,
    )
}

fn behavioral_deviation(
    behavioral: Option<&BehavioralSignals>,
    baseline: &UserBaseline,
) -> RiskFactor {
    let triggered = behavioral
        .map(|signals| {
            baseline.key_interval.z_score(signals.mean_key_interval_ms) > 2.5
                || baseline.mouse_velocity.z_score(signals.mouse_velocity_px_s) > 2.5
                || baseline.action_count.z_score(signals.action_count as f32) > 2.5
        })
        .unwrap_or(false);

    factor(
        "behavioral_deviation",
        "Typing, pointer, or action cadence deviates from the identity baseline.",
        20.0,
        triggered,
        false,
    )
}

fn high_value_new_channel(event: &SignalEvent, baseline: &UserBaseline) -> RiskFactor {
    let triggered = event.event_type == EventType::Transaction
        && event.amount.unwrap_or_default() >= 100_000.0
        && baseline.known_devices.len() <= 1;
    factor(
        "high_value_new_channel",
        "Large transaction before a mature device/session history exists.",
        28.0,
        triggered,
        false,
    )
}

fn aggregate_score(factors: &[RiskFactor]) -> f32 {
    let raw: f32 = factors
        .iter()
        .filter(|factor| factor.triggered)
        .map(|factor| factor.weight)
        .sum();
    (100.0 * (1.0 - (-raw / 80.0).exp())).min(100.0)
}

fn decide(score: f32, factors: &[RiskFactor]) -> Decision {
    if factors
        .iter()
        .any(|factor| factor.triggered && factor.critical)
    {
        Decision::SocAlert
    } else if score >= 70.0 {
        Decision::HardBlock
    } else if score >= 30.0 {
        Decision::SoftChallenge
    } else {
        Decision::SilentPass
    }
}

fn factor(
    name: &str,
    description: &str,
    weight: f32,
    triggered: bool,
    critical: bool,
) -> RiskFactor {
    RiskFactor {
        name: name.to_string(),
        description: description.to_string(),
        weight,
        triggered,
        critical,
    }
}

fn hour_of_day(timestamp: DateTime<Utc>) -> f32 {
    timestamp.hour() as f32 + timestamp.minute() as f32 / 60.0
}

fn haversine_km(a: GeoPoint, b: GeoPoint) -> f64 {
    let radius_km = 6_371.0;
    let d_lat = (b.lat - a.lat).to_radians();
    let d_lon = (b.lon - a.lon).to_radians();
    let lat_a = a.lat.to_radians();
    let lat_b = b.lat.to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat_a.cos() * lat_b.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * radius_km * h.sqrt().asin()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use common::{BehavioralSignals, Channel};
    use uuid::Uuid;

    fn base_event(user_id: &str) -> SignalEvent {
        SignalEvent {
            event_id: Uuid::new_v4(),
            user_id: user_id.to_string(),
            channel: Channel::Web,
            event_type: EventType::Login,
            timestamp: Utc.with_ymd_and_hms(2026, 6, 20, 9, 0, 0).unwrap(),
            device_fingerprint: "device-a".to_string(),
            ip_address: "10.0.0.1".to_string(),
            geo: Some(GeoPoint {
                lat: 23.2156,
                lon: 72.6369,
            }),
            behavioral: Some(BehavioralSignals {
                mean_key_interval_ms: 140.0,
                mouse_velocity_px_s: 560.0,
                session_duration_s: 40.0,
                action_count: 12,
            }),
            failed_login_count_10m: 0,
            amount: None,
            role: None,
        }
    }

    #[test]
    fn first_known_event_passes_silently() {
        let engine = RiskEngine::new();
        let assessment = engine.assess(&base_event("u-1"));

        assert_eq!(assessment.decision, Decision::SilentPass);
        assert!(assessment.score < 30.0);
    }

    #[test]
    fn account_recovery_after_failures_triggers_step_up() {
        let engine = RiskEngine::new();
        engine.assess(&base_event("u-2"));

        let mut event = base_event("u-2");
        event.event_type = EventType::AccountRecovery;
        event.device_fingerprint = "device-b".to_string();
        event.failed_login_count_10m = 4;

        let assessment = engine.assess(&event);

        assert_eq!(assessment.decision, Decision::SoftChallenge);
        assert!(assessment.score >= 30.0);
    }

    #[test]
    fn privileged_off_hours_access_creates_soc_alert() {
        let engine = RiskEngine::new();
        for _ in 0..6 {
            engine.assess(&base_event("admin-1"));
        }

        let mut event = base_event("admin-1");
        event.event_type = EventType::PrivilegedAction;
        event.timestamp = Utc.with_ymd_and_hms(2026, 6, 21, 2, 0, 0).unwrap();

        let assessment = engine.assess(&event);

        assert_eq!(assessment.decision, Decision::SocAlert);
    }

    #[test]
    fn privileged_action_after_failures_alerts_without_prior_baseline() {
        let engine = RiskEngine::new();
        let mut event = base_event("admin-2");
        event.event_type = EventType::PrivilegedAction;
        event.failed_login_count_10m = 5;

        let assessment = engine.assess(&event);

        assert_eq!(assessment.decision, Decision::SocAlert);
    }
}
