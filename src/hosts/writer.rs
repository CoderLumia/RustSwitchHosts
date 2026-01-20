use std::collections::HashMap;
use std::fs;
use crate::config::hosts_scheme::HostsScheme;
use crate::hosts::parser::parse_hosts;
use crate::system::platform::get_hosts_path;
use crate::system::permission_helper::write_hosts_with_permission;

// 生成方案的标记注释（显示名称，ID 用于匹配）
fn get_scheme_marker(scheme_name: &str, scheme_id: &str) -> String {
    format!("# SwitchHosts:{} #id:{}", scheme_name, scheme_id)
}

fn get_scheme_end_marker(scheme_id: &str) -> String {
    format!("# /SwitchHosts #id:{}", scheme_id)
}

// 追加方案到 hosts 文件
pub fn append_scheme_to_hosts(scheme: &HostsScheme) -> Result<(), String> {
    let current_content = read_hosts_file()?;
    
    // 检查是否已经存在该方案（通过 ID 匹配）
    if current_content.contains(&format!("#id:{}", scheme.id)) {
        // 如果已存在，先移除旧内容
        remove_scheme_from_hosts(&scheme.id)?;
        // 重新读取
        let updated_content = read_hosts_file()?;
        return append_scheme_content(&updated_content, scheme);
    }
    
    append_scheme_content(&current_content, scheme)
}

// 追加方案内容
fn append_scheme_content(current_content: &str, scheme: &HostsScheme) -> Result<(), String> {
    let hosts_path = get_hosts_path()?;
    let mut new_lines = Vec::new();
    
    // 保留原有内容
    if !current_content.trim().is_empty() {
        new_lines.push(current_content.trim().to_string());
        new_lines.push("".to_string()); // 添加空行分隔
    }
    
    // 添加方案标记（显示名称，ID 用于匹配）
    new_lines.push(get_scheme_marker(&scheme.name, &scheme.id));
    
    // 添加方案内容
    let entries = parse_hosts(&scheme.content)?;
    for entry in entries {
        let mut line = format!("{} {}", entry.ip, entry.hostnames.join(" "));
        if let Some(comment) = &entry.comment {
            line.push_str(&format!(" {}", comment));
        }
        new_lines.push(line);
    }
    
    // 添加结束标记
    new_lines.push(get_scheme_end_marker(&scheme.id));
    new_lines.push("".to_string()); // 添加空行
    
    let new_content = new_lines.join("\n");
    fs::write(&hosts_path, new_content)
        .map_err(|e| format!("Failed to write hosts file: {}", e))
}

// 从 hosts 文件移除方案
pub fn remove_scheme_from_hosts(scheme_id: &str) -> Result<(), String> {
    let hosts_path = get_hosts_path()?;
    let current_content = read_hosts_file()?;
    
    let id_marker = format!("#id:{}", scheme_id);
    let end_marker = get_scheme_end_marker(scheme_id);
    
    if !current_content.contains(&id_marker) {
        // 方案不存在，直接返回成功
        return Ok(());
    }
    
    let lines: Vec<&str> = current_content.lines().collect();
    let mut new_lines = Vec::new();
    let mut in_scheme = false;
    
    for line in lines {
        // 检查是否是开始标记（通过 ID 匹配）
        if line.contains(&id_marker) && line.contains("SwitchHosts:") {
            in_scheme = true;
            continue; // 跳过开始标记
        }
        
        if in_scheme {
            // 检查是否是结束标记
            if line.trim() == end_marker {
                in_scheme = false;
                continue; // 跳过结束标记
            }
            continue; // 跳过方案内容
        }
        
        new_lines.push(line);
    }
    
    // 移除末尾多余的空行
    while new_lines.last().map(|s| s.trim().is_empty()) == Some(true) {
        new_lines.pop();
    }
    
    let new_content = new_lines.join("\n");
    fs::write(&hosts_path, new_content)
        .map_err(|e| format!("Failed to write hosts file: {}", e))
}

// 保留旧的 merge_schemes 函数用于兼容（如果需要）
pub fn merge_schemes(schemes: &[&HostsScheme]) -> Result<String, String> {
    let mut hostname_to_ip: HashMap<String, String> = HashMap::new();
    let mut comments: Vec<String> = Vec::new();

    for scheme in schemes {
        if !scheme.enabled {
            continue;
        }

        comments.push(format!("# === {} ===", scheme.name));

        let entries = parse_hosts(&scheme.content)?;

        for entry in entries {
            for hostname in &entry.hostnames {
                hostname_to_ip.insert(hostname.clone(), entry.ip.clone());
            }

            if let Some(comment) = &entry.comment {
                comments.push(format!("# {}", comment));
            }
        }
    }

    let mut lines = Vec::new();

    for comment in comments {
        lines.push(comment);
    }

    for (hostname, ip) in hostname_to_ip.iter() {
        lines.push(format!("{} {}", ip, hostname));
    }

    Ok(lines.join("\n"))
}

pub fn read_hosts_file() -> Result<String, String> {
    let hosts_path = get_hosts_path()?;
    
    // 检查文件是否存在
    if !hosts_path.exists() {
        return Err(format!("Hosts file does not exist: {:?}", hosts_path));
    }
    
    // 读取文件原始字节
    let bytes = match fs::read(&hosts_path) {
        Ok(b) => b,
        Err(e) => {
            let error_msg = format!(
                "Failed to read hosts file at {:?}: {} (Error kind: {:?})",
                hosts_path,
                e,
                e.kind()
            );
            eprintln!("{}", error_msg);
            return Err(error_msg);
        }
    };
    
    // 尝试解码
    let content = decode_file_content(&bytes)?;
    Ok(content)
}

// 尝试用多种编码解码文件内容
fn decode_file_content(bytes: &[u8]) -> Result<String, String> {
    // 如果文件为空，直接返回空字符串
    if bytes.is_empty() {
        return Ok(String::new());
    }
    
    // 调试：显示文件的前几个字节
    eprintln!("[DEBUG] File first 10 bytes: {:?}", &bytes[..std::cmp::min(10, bytes.len())]);
    eprintln!("[DEBUG] File length: {} bytes", bytes.len());
    
    // 1. 检查并跳过 UTF-8 BOM (EF BB BF)
    let (content_bytes, has_bom) = if bytes.len() >= 3 && 
        bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        eprintln!("[DEBUG] Detected UTF-8 BOM");
        (&bytes[3..], true)
    } else {
        (bytes, false)
    };
    
    // 2. 尝试直接使用 UTF-8 解码（最常见的编码）
    eprintln!("[DEBUG] Trying UTF-8");
    if let Ok(content) = std::str::from_utf8(content_bytes) {
        eprintln!("[DEBUG] Successfully decoded as UTF-8{}", if has_bom { " with BOM" } else { "" });
        return Ok(content.to_string());
    }
    
    // 3. 尝试使用 UTF-8 损失解码（处理可能的编码错误）
    eprintln!("[DEBUG] Trying UTF-8 lossy");
    let content = String::from_utf8_lossy(content_bytes);
    eprintln!("[DEBUG] Successfully decoded as UTF-8 lossy");
    Ok(content.to_string())
}

pub fn write_hosts_file(content: &str) -> Result<(), String> {
    let hosts_path = get_hosts_path()?;
    fs::write(&hosts_path, content)
        .map_err(|e| format!("Failed to write hosts file: {}", e))
}

// 使用权限提升的方式追加方案
pub fn append_scheme_to_hosts_with_permission(scheme: &HostsScheme) -> Result<(), String> {
    let current_content = read_hosts_file()?;
    
    // 检查是否已经存在该方案
    if current_content.contains(&format!("#id:{}", scheme.id)) {
        remove_scheme_from_hosts_with_permission(&scheme.id)?;
        let updated_content = read_hosts_file()?;
        return append_scheme_content_with_permission(&updated_content, scheme);
    }
    
    append_scheme_content_with_permission(&current_content, scheme)
}

fn append_scheme_content_with_permission(
    current_content: &str,
    scheme: &HostsScheme,
) -> Result<(), String> {
    let mut new_lines = Vec::new();
    
    // 保留原有内容
    if !current_content.trim().is_empty() {
        new_lines.push(current_content.trim().to_string());
        new_lines.push("".to_string());
    }
    
    // 添加方案标记
    new_lines.push(get_scheme_marker(&scheme.name, &scheme.id));
    
    // 添加方案内容
    let entries = parse_hosts(&scheme.content)?;
    for entry in entries {
        let mut line = format!("{} {}", entry.ip, entry.hostnames.join(" "));
        if let Some(comment) = &entry.comment {
            line.push_str(&format!(" {}", comment));
        }
        new_lines.push(line);
    }
    
    // 添加结束标记
    new_lines.push(get_scheme_end_marker(&scheme.id));
    new_lines.push("".to_string());
    
    let new_content = new_lines.join("\n");
    write_hosts_with_permission(&new_content)
}

// 使用权限提升的方式移除方案
pub fn remove_scheme_from_hosts_with_permission(scheme_id: &str) -> Result<(), String> {
    let current_content = read_hosts_file()?;
    
    let id_marker = format!("#id:{}", scheme_id);
    let end_marker = get_scheme_end_marker(scheme_id);
    
    if !current_content.contains(&id_marker) {
        return Ok(());
    }
    
    let lines: Vec<&str> = current_content.lines().collect();
    let mut new_lines = Vec::new();
    let mut in_scheme = false;
    
    for line in lines {
        if line.contains(&id_marker) && line.contains("SwitchHosts:") {
            in_scheme = true;
            continue;
        }
        
        if in_scheme {
            if line.trim() == end_marker {
                in_scheme = false;
                continue;
            }
            continue;
        }
        
        new_lines.push(line);
    }
    
    // 移除末尾多余的空行
    while new_lines.last().map(|s| s.trim().is_empty()) == Some(true) {
        new_lines.pop();
    }
    
    let new_content = new_lines.join("\n");
    write_hosts_with_permission(&new_content)
}
