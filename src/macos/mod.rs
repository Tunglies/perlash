use crate::PerlashPermissionsExt;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

pub struct MacOSPermissions;

impl PerlashPermissionsExt for MacOSPermissions {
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

        let escaped_path = file_path.replace("'", "'\\''");
        let scripts = format!(
            "do shell script \"chown root:wheel '{0}' && chmod {1:o} '{0}'\" \
             with prompt \"Perlash needs authorization to configure Mihomo kernel's TUN mode permissions.\" \
             with administrator privileges",
            escaped_path, target_mode
        );

        execute_applescript(&scripts)
    }
}

fn execute_applescript(script: &str) -> Result<(), std::io::Error> {
    let output = Command::new("osascript").arg("-e").arg(script).output()?;

    if output.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr);
        Err(std::io::Error::other(format!(
            "AppleScript execution failed: {}",
            err
        )))
    }
}
