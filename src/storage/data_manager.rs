use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::config::hosts_scheme::HostsScheme;
use crate::storage::paths::get_data_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub version: String,
    pub schemes: Vec<HostsScheme>,
    pub active_scheme_ids: Vec<String>,
}

pub struct DataManager {
    data_path: PathBuf,
}

impl DataManager {
    pub fn new() -> Result<Self, String> {
        let data_path = get_data_path()?;
        let manager = Self { data_path };
        
        // 检查数据文件权限（如果文件存在）
        manager.check_data_file_permission()?;
        
        Ok(manager)
    }
    
    /// 检查数据文件权限，如果无法写入则返回错误
    fn check_data_file_permission(&self) -> Result<(), String> {
        if self.data_path.exists() {
            // 尝试以写入模式打开文件来检查权限
            match std::fs::OpenOptions::new()
                .write(true)
                .open(&self.data_path)
            {
                Ok(_) => Ok(()),
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::PermissionDenied {
                        let user = std::env::var("USER").unwrap_or_else(|_| "your_user".to_string());
                        Err(format!(
                            "数据文件权限错误：文件 ~/.SwitchHosts/data.json 属于 root 用户，当前用户无法写入。\n\n\
                            请运行以下命令修复权限：\n\n\
                            sudo chown {} ~/.SwitchHosts/data.json\n\n\
                            或者删除该文件后重新创建：\n\n\
                            sudo rm ~/.SwitchHosts/data.json",
                            user
                        ))
                    } else {
                        Err(format!("无法访问数据文件: {}", e))
                    }
                }
            }
        } else {
            // 文件不存在，检查目录权限
            if let Some(parent) = self.data_path.parent() {
                // 尝试创建目录（如果不存在）
                match std::fs::create_dir_all(parent) {
                    Ok(_) => Ok(()),
                    Err(e) => Err(format!("无法创建数据目录: {}", e)),
                }
            } else {
                Ok(())
            }
        }
    }

    /// Create a DataManager with a custom path (for testing)
    pub fn with_path(data_path: std::path::PathBuf) -> Self {
        Self { data_path }
    }

    pub fn load_schemes(&self) -> Result<Vec<HostsScheme>, String> {
        if !self.data_path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&self.data_path)
            .map_err(|e| format!("Failed to read data file: {}", e))?;

        let app_data: AppData = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse data file: {}", e))?;

        Ok(app_data.schemes)
    }

    pub fn save_schemes(&self, schemes: &[HostsScheme]) -> Result<(), String> {
        if let Some(parent) = self.data_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create data directory: {}", e))?;
        }

        let app_data = AppData {
            version: "1.0.0".to_string(),
            schemes: schemes.to_vec(),
            active_scheme_ids: schemes
                .iter()
                .filter(|s| s.enabled)
                .map(|s| s.id.clone())
                .collect(),
        };

        let content = serde_json::to_string_pretty(&app_data)
            .map_err(|e| format!("Failed to serialize data: {}", e))?;

        // 尝试写入文件
        match fs::write(&self.data_path, &content) {
            Ok(_) => Ok(()),
            Err(e) => {
                // 如果是权限错误，提供明确的错误信息和修复建议
                if e.kind() == std::io::ErrorKind::PermissionDenied {
                    let user = std::env::var("USER").unwrap_or_else(|_| "your_user".to_string());
                    Err(format!(
                        "无法写入数据文件（权限被拒绝）。\n\n\
                        数据文件可能属于 root 用户。请运行以下命令修复权限：\n\n\
                        sudo chown {} ~/.SwitchHosts/data.json\n\n\
                        或者删除该文件后重新创建：\n\n\
                        sudo rm ~/.SwitchHosts/data.json\n\n\
                        原始错误: {}",
                        user, e
                    ))
                } else {
                    Err(format!("Failed to write data file: {}", e))
                }
            }
        }
    }
}

impl Default for DataManager {
    fn default() -> Self {
        Self::new().expect("Failed to create DataManager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use crate::config::hosts_scheme::HostsScheme;

    fn create_test_scheme(id: &str, name: &str, enabled: bool) -> HostsScheme {
        HostsScheme {
            id: id.to_string(),
            name: name.to_string(),
            description: None,
            content: format!("127.0.0.1 {}.local", id),
            enabled,
            order: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[test]
    fn test_load_schemes_empty() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let schemes = manager.load_schemes().unwrap();
        assert_eq!(schemes.len(), 0);
    }

    #[test]
    fn test_save_and_load_schemes() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let schemes = vec![
            create_test_scheme("scheme-1", "Test Scheme 1", true),
            create_test_scheme("scheme-2", "Test Scheme 2", false),
        ];
        
        manager.save_schemes(&schemes).unwrap();
        
        let loaded = manager.load_schemes().unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].name, "Test Scheme 1");
        assert_eq!(loaded[1].name, "Test Scheme 2");
    }

    #[test]
    fn test_save_schemes_creates_directory() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("nested").join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let schemes = vec![create_test_scheme("scheme-1", "Test Scheme", true)];
        
        manager.save_schemes(&schemes).unwrap();
        
        assert!(data_path.exists());
        assert!(data_path.parent().unwrap().exists());
    }

    #[test]
    fn test_save_schemes_with_enabled_flag() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let schemes = vec![
            create_test_scheme("scheme-1", "Enabled Scheme", true),
            create_test_scheme("scheme-2", "Disabled Scheme", false),
            create_test_scheme("scheme-3", "Another Enabled", true),
        ];
        
        manager.save_schemes(&schemes).unwrap();
        
        let content = fs::read_to_string(&data_path).unwrap();
        let app_data: AppData = serde_json::from_str(&content).unwrap();
        
        assert_eq!(app_data.active_scheme_ids.len(), 2);
        assert!(app_data.active_scheme_ids.contains(&"scheme-1".to_string()));
        assert!(app_data.active_scheme_ids.contains(&"scheme-3".to_string()));
        assert!(!app_data.active_scheme_ids.contains(&"scheme-2".to_string()));
    }

    #[test]
    fn test_update_existing_schemes() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let mut schemes = vec![create_test_scheme("scheme-1", "Original Name", true)];
        manager.save_schemes(&schemes).unwrap();
        
        schemes[0].name = "Updated Name".to_string();
        schemes[0].content = "127.0.0.1 updated.local".to_string();
        manager.save_schemes(&schemes).unwrap();
        
        let loaded = manager.load_schemes().unwrap();
        assert_eq!(loaded[0].name, "Updated Name");
        assert_eq!(loaded[0].content, "127.0.0.1 updated.local");
    }

    #[test]
    fn test_delete_scheme() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let mut schemes = vec![
            create_test_scheme("scheme-1", "Scheme 1", true),
            create_test_scheme("scheme-2", "Scheme 2", true),
            create_test_scheme("scheme-3", "Scheme 3", true),
        ];
        
        manager.save_schemes(&schemes).unwrap();
        
        schemes.retain(|s| s.id != "scheme-2");
        manager.save_schemes(&schemes).unwrap();
        
        let loaded = manager.load_schemes().unwrap();
        assert_eq!(loaded.len(), 2);
        assert!(!loaded.iter().any(|s| s.id == "scheme-2"));
    }

    #[test]
    fn test_empty_schemes_list() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let schemes: Vec<HostsScheme> = vec![];
        manager.save_schemes(&schemes).unwrap();
        
        let loaded = manager.load_schemes().unwrap();
        assert_eq!(loaded.len(), 0);
    }

    #[test]
    fn test_large_schemes_list() {
        let temp_dir = TempDir::new().unwrap();
        let data_path = temp_dir.path().join("data.json");
        
        let manager = DataManager {
            data_path: data_path.clone(),
        };
        
        let schemes: Vec<HostsScheme> = (0..100)
            .map(|i| create_test_scheme(&format!("scheme-{}", i), &format!("Scheme {}", i), i % 2 == 0))
            .collect();
        
        manager.save_schemes(&schemes).unwrap();
        
        let loaded = manager.load_schemes().unwrap();
        assert_eq!(loaded.len(), 100);
    }
}
