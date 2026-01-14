use std::fs;
use std::path::PathBuf;
use std::process::Command;
use crate::system::platform::get_hosts_path;

pub fn write_hosts_with_permission(content: &str) -> Result<(), String> {
    let hosts_path = get_hosts_path()?;
    
    // 创建临时脚本文件
    let temp_script = create_temp_script(content, &hosts_path)?;
    
    // 使用权限提升执行脚本
    let result = execute_with_permission(&temp_script);
    
    // 清理临时文件
    fs::remove_file(&temp_script).ok();
    
    result
}

fn create_temp_script(content: &str, hosts_path: &PathBuf) -> Result<PathBuf, String> {
    let temp_dir = std::env::temp_dir();
    let script_path = temp_dir.join(format!("switchhosts_write_{}.sh", uuid::Uuid::new_v4()));
    
    // 转义内容中的特殊字符
    let escaped_content = content
        .replace('\\', "\\\\")
        .replace('$', "\\$")
        .replace('`', "\\`");
    
    let script_content = format!(
        r#"#!/bin/bash
# SwitchHosts Helper Script
# This script is executed with elevated privileges

cat > "{}" << 'SWITCHHOSTS_EOF'
{}
SWITCHHOSTS_EOF
"#,
        hosts_path.display(),
        escaped_content
    );
    
    fs::write(&script_path, script_content)
        .map_err(|e| format!("Failed to create script: {}", e))?;
    
    // 设置执行权限
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&script_path)
            .map_err(|e| format!("Failed to get script metadata: {}", e))?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script_path, perms)
            .map_err(|e| format!("Failed to set script permissions: {}", e))?;
    }
    
    Ok(script_path)
}

fn execute_with_permission(script_path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let script_path_str = script_path.display().to_string();
        // 转义单引号
        let escaped_path = script_path_str.replace('\'', "'\\''");
        
        let command = format!(
            r#"do shell script "bash '{}'" with administrator privileges"#,
            escaped_path
        );
        
        let output = Command::new("osascript")
            .arg("-e")
            .arg(&command)
            .output()
            .map_err(|e| format!("Failed to execute osascript: {}", e))?;
        
        if output.status.success() {
            Ok(())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            Err(format!("Permission denied or execution failed: {}", error))
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        let output = Command::new("pkexec")
            .arg("bash")
            .arg(script_path)
            .output()
            .map_err(|e| format!("Failed to execute pkexec: {}", e))?;
        
        if output.status.success() {
            Ok(())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            Err(format!("Permission denied: {}", error))
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        // Windows 实现待完成
        Err("Windows implementation not yet completed".to_string())
    }
    
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Err("Unsupported platform".to_string())
    }
}
