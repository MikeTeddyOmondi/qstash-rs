use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishResponse {
    #[serde(rename = "messageId")]
    pub message_id: String,
    #[serde(rename = "url")]
    pub url: Option<String>,
    #[serde(rename = "deduplicated")]
    pub deduplicated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchResponse {
    pub messages: Vec<PublishResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleResponse {
    #[serde(rename = "scheduleId")]
    pub schedule_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    #[serde(rename = "messageId")]
    pub message_id: String,
    pub state: String,
    pub url: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "nextDeliveryTime")]
    pub next_delivery_time: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogsResponse {
    pub cursor: Option<String>,
    pub events: Vec<LogEntry>,
}

pub type Headers = HashMap<String, String>;

#[derive(Debug, Clone)]
pub enum Destination {
    Url(String),
    UrlGroup(String),
}

impl Destination {
    pub fn url(&self) -> &str {
        match self {
            Destination::Url(url) => url,
            Destination::UrlGroup(group) => group,
        }
    }
}
