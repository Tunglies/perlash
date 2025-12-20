use crate::PerlashPermissionsExt;

use std::fs;
use std::os::unix::fs::PermissionsExt;

pub struct LinuxPermissions;

impl PerlashPermissionsExt for LinuxPermissions {
    fn is_permissions_able_to_tun(&self, mode: u32) -> bool {
        // Checking if the setuid bit (0o4000) is set
        (mode & 0o4000) != 0
    }

    fn get_file_permissions(&self, file_path: &str) -> std::io::Result<u32> {
        let metadata = fs::metadata(file_path)?;
        let permissions = metadata.permissions();
        Ok(permissions.mode())
    }

    fn eval_file_permissions(&self, file_path: &str) -> Result<(), std::io::Error> {
        self.is_file_exists(file_path)?;

        let permissions = self.get_file_permissions(file_path)?;
        if self.is_permissions_able_to_tun(permissions) {
            return Ok(());
        }

        // Setuid + rwxr-xr-x
        let target_mode = 0o4000 | 0o0755;
        fs::set_permissions(file_path, fs::Permissions::from_mode(target_mode))?;

        Ok(())
    }
}
