use std::process::ExitStatus;

pub fn ensure_command_success(status: &ExitStatus, name: String) -> Result<(), std::io::Error> {
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Command '{}' failed with status {}", name, status),
        ))
    }
}
