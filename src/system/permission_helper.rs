use std::fs;
use std::path::PathBuf;
use std::process::Command;
use uuid::Uuid;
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
    
    #[cfg(target_os = "windows")]
    let script_path = temp_dir.join(format!("switchhosts_write_{}.ps1", Uuid::new_v4()));
    
    #[cfg(not(target_os = "windows"))]
    let script_path = temp_dir.join(format!("switchhosts_write_{}.sh", Uuid::new_v4()));
    
    #[cfg(target_os = "windows")] {
        // Windows PowerShell 脚本
        let script_content = format!(
            r#"# SwitchHosts Helper Script
# This script is executed with elevated privileges

$content = @'
{}
'@

Set-Content -Path "{}" -Value $content -Force
"#,
            content, // PowerShell here-string 不需要转义
            hosts_path.display()
        );
        
        fs::write(&script_path, script_content)
            .map_err(|e| format!("Failed to create PowerShell script: {}", e))?;
    }
    
    #[cfg(not(target_os = "windows"))] {
        // Unix bash 脚本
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
            .map_err(|e| format!("Failed to create bash script: {}", e))?;
        
        // 设置执行权限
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

fn execute_with_permission(_script_path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let script_path_str = _script_path.display().to_string();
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
            .arg(_script_path)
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
        // Windows PowerShell 权限提升执行
        let output = Command::new("powershell")
            .arg("-Command")
            .arg(format!(
                "Start-Process powershell -ArgumentList '-ExecutionPolicy Bypass -File \"{}\"' -Verb RunAs -Wait",
                _script_path.display()
            ))
            .output()
            .map_err(|e| format!("Failed to execute PowerShell with elevated privileges: {}", e))?;
        
        if output.status.success() {
            Ok(())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            Err(format!("Permission denied or execution failed. Stdout: {}, Stderr: {}", stdout, error))
        }
    }
    
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Err("Unsupported platform".to_string())
    }
}
