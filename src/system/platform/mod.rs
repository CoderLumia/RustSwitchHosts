pub mod macos;
pub mod linux;
pub mod windows;

#[cfg(target_os = "macos")]
pub use macos::get_hosts_path;

#[cfg(target_os = "linux")]
pub use linux::get_hosts_path;

#[cfg(target_os = "windows")]
pub use windows::get_hosts_path;
