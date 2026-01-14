use std::path::PathBuf;

pub fn get_data_path() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or("Failed to get home directory")?;

    let app_dir = home_dir.join(".SwitchHosts");
    Ok(app_dir.join("data.json"))
}

pub fn get_config_path() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or("Failed to get home directory")?;

    let app_dir = home_dir.join(".SwitchHosts");
    Ok(app_dir.join("config.json"))
}

pub fn get_history_path() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or("Failed to get home directory")?;
    
    let app_dir = home_dir.join(".SwitchHosts");
    Ok(app_dir.join("history.json"))
}
