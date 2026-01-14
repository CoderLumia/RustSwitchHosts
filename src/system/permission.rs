use std::fs;
use crate::system::platform::get_hosts_path;

pub fn check_permission() -> Result<bool, String> {
    let hosts_path = get_hosts_path()?;

    // 检查文件是否存在
    if !hosts_path.exists() {
        return Err(format!("Hosts file does not exist: {:?}", hosts_path));
    }

    // 检查文件元数据
    let _metadata = match fs::metadata(&hosts_path) {
        Ok(m) => m,
        Err(e) => {
            let error_msg = format!(
                "Failed to get metadata for hosts file at {:?}: {}",
                hosts_path, e
            );
            eprintln!("{}", error_msg);
            return Err(error_msg);
        }
    };

    // 尝试以写入模式打开文件（这是检查写权限的方式）
    match fs::OpenOptions::new()
        .write(true)
        .open(&hosts_path)
    {
        Ok(_) => {
            eprintln!("Permission check: Can write to hosts file");
            Ok(true)
        }
        Err(e) => {
            let error_msg = format!(
                "Cannot write to hosts file at {:?}: {} (Error kind: {:?})",
                hosts_path, e, e.kind()
            );
            eprintln!("{}", error_msg);
            Ok(false)
        }
    }
}
