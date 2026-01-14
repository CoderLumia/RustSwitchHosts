pub mod data_manager;
pub mod paths;
pub mod history;
pub mod history_manager;

pub use data_manager::{DataManager, AppData};
pub use history::{HistoryAction, HostsHistory, HistoryData};
pub use history_manager::HistoryManager;