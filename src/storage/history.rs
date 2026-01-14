use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum HistoryAction {
    #[serde(rename = "scheme_enabled")]
    SchemeEnabled {
        scheme_id: String,
        scheme_name: String,
    },
    #[serde(rename = "scheme_disabled")]
    SchemeDisabled {
        scheme_id: String,
        scheme_name: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostsHistory {
    pub id: String,
    pub action: HistoryAction,
    pub hosts_content: String,
    pub timestamp: DateTime<Utc>,
    pub user: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryData {
    pub version: String,
    pub histories: Vec<HostsHistory>,
    pub max_records: u32,
}

impl Default for HistoryData {
    fn default() -> Self {
        Self {
            version: "1.0.0".to_string(),
            histories: Vec::new(),
            max_records: 50,
        }
    }
}
