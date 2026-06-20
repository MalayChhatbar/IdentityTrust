use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Web,
    Mobile,
    Api,
    Branch,
    Internal,
    CallCenter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    Login,
    LoginFailure,
    AccountRecovery,
    Onboarding,
    Transaction,
    PrivilegedAction,
    KycDocumentUpload,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPoint {
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BehavioralSignals {
    pub mean_key_interval_ms: f32,
    pub mouse_velocity_px_s: f32,
    pub session_duration_s: f32,
    pub action_count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignalEvent {
    #[serde(default = "Uuid::new_v4")]
    pub event_id: Uuid,
    pub user_id: String,
    pub channel: Channel,
    pub event_type: EventType,
    #[serde(default = "Utc::now")]
    pub timestamp: DateTime<Utc>,
    pub device_fingerprint: String,
    pub ip_address: String,
    pub geo: Option<GeoPoint>,
    pub behavioral: Option<BehavioralSignals>,
    #[serde(default)]
    pub failed_login_count_10m: u32,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    SilentPass,
    SoftChallenge,
    HardBlock,
    SocAlert,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskFactor {
    pub name: String,
    pub description: String,
    pub weight: f32,
    pub triggered: bool,
    pub critical: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub event_id: Uuid,
    pub user_id: String,
    pub channel: Channel,
    pub event_type: EventType,
    pub score: f32,
    pub decision: Decision,
    pub contributing_factors: Vec<RiskFactor>,
    pub assessed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashboardEvent {
    pub event: SignalEvent,
    pub assessment: RiskAssessment,
}
