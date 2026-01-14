#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rust_switch_hosts::config::hosts_scheme::HostsScheme;
use rust_switch_hosts::storage::{DataManager, HistoryManager, HistoryAction, HostsHistory};
use rust_switch_hosts::hosts::writer::{
    merge_schemes, read_hosts_file, write_hosts_file,
    append_scheme_to_hosts_with_permission,
    remove_scheme_from_hosts_with_permission,
};
use rust_switch_hosts::system::permission::check_permission;

// 方案管理 Commands

#[tauri::command]
async fn get_schemes() -> Result<Vec<HostsScheme>, String> {
    let manager = DataManager::new()?;
    manager.load_schemes()
}

#[tauri::command]
async fn get_scheme(id: String) -> Result<HostsScheme, String> {
    let manager = DataManager::new()?;
    let schemes = manager.load_schemes()?;
    
    schemes
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("Scheme with id '{}' not found", id))
}

#[tauri::command]
async fn create_scheme(
    name: String,
    content: String,
    description: Option<String>,
) -> Result<HostsScheme, String> {
    let mut scheme = HostsScheme::new(name, content);
    if let Some(desc) = description {
        scheme.description = Some(desc);
    }
    
    let manager = DataManager::new()?;
    let mut schemes = manager.load_schemes()?;
    schemes.push(scheme.clone());
    
    manager.save_schemes(&schemes)?;
    Ok(scheme)
}

#[tauri::command]
async fn update_scheme(
    id: String,
    name: Option<String>,
    content: Option<String>,
    description: Option<String>,
) -> Result<HostsScheme, String> {
    let manager = DataManager::new()?;
    let mut schemes = manager.load_schemes()?;
    
    let scheme = schemes
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("Scheme with id '{}' not found", id))?;
    
    scheme.update(name, content, description);
    let updated_scheme = scheme.clone();
    
    manager.save_schemes(&schemes)?;
    Ok(updated_scheme)
}

#[tauri::command]
async fn delete_scheme(id: String) -> Result<(), String> {
    eprintln!("[DEBUG] delete_scheme called: id={}", id);
    
    let manager = DataManager::new()?;
    let mut schemes = manager.load_schemes()?;
    
    // 检查方案是否存在
    let scheme = schemes.iter().find(|s| s.id == id);
    if scheme.is_none() {
        return Err(format!("Scheme with id '{}' not found", id));
    }
    
    let scheme = scheme.unwrap();
    
    // 只允许删除停用的方案
    if scheme.enabled {
        return Err("Cannot delete enabled scheme. Please disable it first.".to_string());
    }
    
    // 从列表中移除
    schemes.retain(|s| s.id != id);
    
    // 保存
    manager.save_schemes(&schemes)?;
    eprintln!("[DEBUG] Scheme deleted successfully: id={}", id);
    Ok(())
}

#[tauri::command]
async fn toggle_scheme(id: String, enabled: bool) -> Result<(), String> {
    eprintln!("[DEBUG] toggle_scheme called: id={}, enabled={}", id, enabled);
    
    let manager = DataManager::new()?;
    let mut schemes = manager.load_schemes()?;
    
    let scheme = schemes
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("Scheme with id '{}' not found", id))?
        .clone();
    
    // 先更新状态
    if let Some(s) = schemes.iter_mut().find(|s| s.id == id) {
        s.enabled = enabled;
    }
    
    // 保存状态
    manager.save_schemes(&schemes)?;
    
    // 使用权限提升的方式操作 hosts 文件
    if enabled {
        eprintln!("[DEBUG] Appending scheme to hosts file with permission");
        append_scheme_to_hosts_with_permission(&scheme)?;
    } else {
        eprintln!("[DEBUG] Removing scheme from hosts file with permission");
        remove_scheme_from_hosts_with_permission(&id)?;
    }
    
    // 读取变更后的系统 hosts 文件全量内容
    let hosts_content = read_hosts_file()?;
    
    // 记录历史
    let history_manager = HistoryManager::new()?;
    let action = if enabled {
        HistoryAction::SchemeEnabled {
            scheme_id: id.clone(),
            scheme_name: scheme.name.clone(),
        }
    } else {
        HistoryAction::SchemeDisabled {
            scheme_id: id.clone(),
            scheme_name: scheme.name.clone(),
        }
    };
    
    history_manager.add_history(action, hosts_content)?;
    
    Ok(())
}

// Hosts 文件操作 Commands

#[tauri::command]
async fn read_hosts_file_cmd() -> Result<String, String> {
    eprintln!("[DEBUG] read_hosts_file_cmd called");
    let result = read_hosts_file();
    match &result {
        Ok(content) => {
            eprintln!("[DEBUG] Successfully read hosts file, length: {} bytes", content.len());
        }
        Err(e) => {
            eprintln!("[DEBUG] Failed to read hosts file: {}", e);
        }
    }
    result
}

#[tauri::command]
async fn write_hosts_file_cmd(content: String) -> Result<(), String> {
    write_hosts_file(&content)
}

#[tauri::command]
async fn apply_schemes() -> Result<(), String> {
    let manager = DataManager::new()?;
    let schemes = manager.load_schemes()?;
    
    let enabled_schemes: Vec<&HostsScheme> = schemes
        .iter()
        .filter(|s| s.enabled)
        .collect();
    
    if enabled_schemes.is_empty() {
        return Err("No enabled schemes to apply".to_string());
    }
    
    let merged_content = merge_schemes(&enabled_schemes)?;
    write_hosts_file(&merged_content)?;
    
    Ok(())
}

#[tauri::command]
async fn check_permission_cmd() -> Result<bool, String> {
    eprintln!("[DEBUG] check_permission_cmd called");
    let result = check_permission();
    match &result {
        Ok(has_permission) => {
            eprintln!("[DEBUG] Permission check result: {}", has_permission);
        }
        Err(e) => {
            eprintln!("[DEBUG] Permission check error: {}", e);
        }
    }
    result
}

// 历史记录 Commands

#[tauri::command]
async fn get_hosts_history(limit: Option<usize>) -> Result<Vec<HostsHistory>, String> {
    let manager = HistoryManager::new()?;
    manager.get_histories(limit)
}

#[tauri::command]
async fn get_history_detail(id: String) -> Result<HostsHistory, String> {
    let manager = HistoryManager::new()?;
    manager.get_history(&id)
}

#[tauri::command]
async fn get_history_content(id: String) -> Result<String, String> {
    let manager = HistoryManager::new()?;
    manager.get_history_content(&id)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_schemes,
            get_scheme,
            create_scheme,
            update_scheme,
            delete_scheme,
            toggle_scheme,
            read_hosts_file_cmd,
            write_hosts_file_cmd,
            apply_schemes,
            check_permission_cmd,
            get_hosts_history,
            get_history_detail,
            get_history_content,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
