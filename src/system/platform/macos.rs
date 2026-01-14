use std::path::PathBuf;

pub fn get_hosts_path() -> Result<PathBuf, String> {
    Ok(PathBuf::from("/etc/hosts"))
}
