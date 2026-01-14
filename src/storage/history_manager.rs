use std::fs;
use std::path::PathBuf;
use serde_json;
use crate::storage::paths::get_history_path;
use crate::storage::history::{HistoryData, HostsHistory, HistoryAction};
use chrono::Utc;

pub struct HistoryManager {
    history_path: PathBuf,
    max_records: u32,
}

impl HistoryManager {
    pub fn new() -> Result<Self, String> {
        let history_path = get_history_path()?;
        Ok(Self {
            history_path,
            max_records: 50,
        })
    }

    /// Create a HistoryManager with a custom path (for testing)
    pub fn with_path(history_path: PathBuf) -> Self {
        Self {
            history_path,
            max_records: 50,
        }
    }

    fn load_history(&self) -> Result<HistoryData, String> {
        if !self.history_path.exists() {
            return Ok(HistoryData::default());
        }

        let content = fs::read_to_string(&self.history_path)
            .map_err(|e| format!("Failed to read history file: {}", e))?;

        let history_data: HistoryData = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse history file: {}", e))?;

        Ok(history_data)
    }

    fn save_history(&self, history_data: &HistoryData) -> Result<(), String> {
        if let Some(parent) = self.history_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create history directory: {}", e))?;
        }

        let content = serde_json::to_string_pretty(history_data)
            .map_err(|e| format!("Failed to serialize history: {}", e))?;

        fs::write(&self.history_path, content)
            .map_err(|e| format!("Failed to write history file: {}", e))?;

        Ok(())
    }

    pub fn add_history(
        &self,
        action: HistoryAction,
        hosts_content: String,
    ) -> Result<(), String> {
        let mut history_data = self.load_history()?;

        let new_history = HostsHistory {
            id: uuid::Uuid::new_v4().to_string(),
            action,
            hosts_content,
            timestamp: Utc::now(),
            user: std::env::var("USER").ok(),
        };

        history_data.histories.push(new_history);

        // 限制记录数量
        if history_data.histories.len() > self.max_records as usize {
            history_data.histories.remove(0);
        }

        self.save_history(&history_data)
    }

    pub fn get_histories(&self, limit: Option<usize>) -> Result<Vec<HostsHistory>, String> {
        let history_data = self.load_history()?;
        let mut histories = history_data.histories;

        // 按时间倒序排列
        histories.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        // 限制数量
        if let Some(limit) = limit {
            histories.truncate(limit);
        }

        Ok(histories)
    }

    pub fn get_history(&self, id: &str) -> Result<HostsHistory, String> {
        let history_data = self.load_history()?;
        history_data
            .histories
            .iter()
            .find(|h| h.id == id)
            .cloned()
            .ok_or_else(|| format!("History not found: {}", id))
    }

    pub fn get_history_content(&self, id: &str) -> Result<String, String> {
        let history = self.get_history(id)?;
        Ok(history.hosts_content)
    }
}
