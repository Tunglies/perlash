#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
use crate::linux::LinuxPermissions as PlatformPermissions;
#[cfg(target_os = "macos")]
use crate::macos::MacOSPermissions as PlatformPermissions;
#[cfg(target_os = "windows")]
use crate::windows::WindowsPermissions as PlatformPermissions;

pub fn eval_file_permissions(file_path: &str) -> std::io::Result<()> {
    PlatformPermissions {}.eval_file_permissions(file_path)
}

trait PerlashPermissionsExt {
    fn is_file_exists(&self, file_path: &str) -> Result<bool, std::io::Error> {
        std::fs::exists(file_path)
    }
    fn is_permissions_able_to_tun(&self, mode: u32) -> bool;
    fn get_file_permissions(&self, file_path: &str) -> std::io::Result<u32>;
    fn eval_file_permissions(&self, file_path: &str) -> Result<(), std::io::Error>;
}
