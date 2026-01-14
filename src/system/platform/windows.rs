use std::path::PathBuf;
use std::env;

pub fn get_hosts_path() -> Result<PathBuf, String> {
    let system_root = env::var("SystemRoot")
        .unwrap_or_else(|_| "C:\\Windows".to_string());
    Ok(PathBuf::from(format!("{}\\System32\\drivers\\etc\\hosts", system_root)))
}
