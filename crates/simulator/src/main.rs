use anyhow::Context;
use chrono::{Duration, Utc};
use common::{BehavioralSignals, Channel, EventType, GeoPoint, SignalEvent};
use rand::{Rng, seq::SliceRandom};
use uuid::Uuid;

const DEFAULT_GATEWAY: &str = "http://127.0.0.1:8080";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let gateway = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_GATEWAY.to_string());
    let client = reqwest::Client::new();
    let mut rng = rand::thread_rng();

    println!("sending synthetic multi-channel traffic to {gateway}");

    for tick in 0..32 {
        let event = match tick {
            8 => recovery_attack(),
            16 => impossible_travel(),
            24 => privileged_misuse(),
            _ => normal_event(tick, &mut rng),
        };

        let response = client
            .post(format!("{gateway}/v1/events"))
            .json(&event)
            .send()
            .await
            .context("posting event to gateway")?;

        let body = response.text().await.context("reading gateway response")?;
        println!("{tick:02}: {}", body);
        tokio::time::sleep(std::time::Duration::from_millis(450)).await;
    }

    Ok(())
}

fn normal_event(tick: usize, rng: &mut impl Rng) -> SignalEvent {
    let users = ["cust-1042", "cust-2048", "cust-3099", "teller-17"];
    let channels = [Channel::Web, Channel::Mobile, Channel::Api, Channel::Branch];
    let user_id = users.choose(rng).unwrap().to_string();
    let channel = *channels.choose(rng).unwrap();

    SignalEvent {
        event_id: Uuid::new_v4(),
        user_id,
        channel,
        event_type: if tick.is_multiple_of(7) {
            EventType::Transaction
        } else {
            EventType::Login
        },
        timestamp: Utc::now(),
        device_fingerprint: format!("trusted-device-{}", tick % 4),
        ip_address: format!("203.0.113.{}", 10 + tick),
        geo: Some(GeoPoint {
            lat: 23.2156 + rng.gen_range(-0.03..0.03),
            lon: 72.6369 + rng.gen_range(-0.03..0.03),
        }),
        behavioral: Some(BehavioralSignals {
            mean_key_interval_ms: rng.gen_range(125.0..170.0),
            mouse_velocity_px_s: rng.gen_range(450.0..720.0),
            session_duration_s: rng.gen_range(32.0..95.0),
            action_count: rng.gen_range(9..24),
        }),
        failed_login_count_10m: 0,
        amount: Some(rng.gen_range(1_500.0..18_000.0)),
        role: None,
    }
}

fn recovery_attack() -> SignalEvent {
    SignalEvent {
        event_id: Uuid::new_v4(),
        user_id: "cust-1042".to_string(),
        channel: Channel::Web,
        event_type: EventType::AccountRecovery,
        timestamp: Utc::now(),
        device_fingerprint: "fresh-browser-profile".to_string(),
        ip_address: "198.51.100.44".to_string(),
        geo: Some(GeoPoint {
            lat: 28.6139,
            lon: 77.2090,
        }),
        behavioral: Some(BehavioralSignals {
            mean_key_interval_ms: 55.0,
            mouse_velocity_px_s: 1_480.0,
            session_duration_s: 8.0,
            action_count: 61,
        }),
        failed_login_count_10m: 5,
        amount: None,
        role: None,
    }
}

fn impossible_travel() -> SignalEvent {
    SignalEvent {
        event_id: Uuid::new_v4(),
        user_id: "cust-2048".to_string(),
        channel: Channel::Mobile,
        event_type: EventType::Transaction,
        timestamp: Utc::now() + Duration::minutes(4),
        device_fingerprint: "trusted-device-1".to_string(),
        ip_address: "192.0.2.88".to_string(),
        geo: Some(GeoPoint {
            lat: 51.5072,
            lon: -0.1276,
        }),
        behavioral: Some(BehavioralSignals {
            mean_key_interval_ms: 148.0,
            mouse_velocity_px_s: 580.0,
            session_duration_s: 37.0,
            action_count: 12,
        }),
        failed_login_count_10m: 0,
        amount: Some(220_000.0),
        role: None,
    }
}

fn privileged_misuse() -> SignalEvent {
    SignalEvent {
        event_id: Uuid::new_v4(),
        user_id: "admin-77".to_string(),
        channel: Channel::Internal,
        event_type: EventType::PrivilegedAction,
        timestamp: Utc::now(),
        device_fingerprint: "unknown-vdi-session".to_string(),
        ip_address: "198.51.100.72".to_string(),
        geo: Some(GeoPoint {
            lat: 19.0760,
            lon: 72.8777,
        }),
        behavioral: Some(BehavioralSignals {
            mean_key_interval_ms: 52.0,
            mouse_velocity_px_s: 1_600.0,
            session_duration_s: 9.0,
            action_count: 76,
        }),
        failed_login_count_10m: 5,
        amount: None,
        role: Some("database_admin".to_string()),
    }
}
