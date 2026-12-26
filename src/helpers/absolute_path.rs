use std::path::Path;

const WINDOWS_PREFIX: &str = "\\\\?\\";

pub fn to_display(path: &Path) -> String {
    let path = path.display().to_string();

    path.strip_prefix(WINDOWS_PREFIX)
        .unwrap_or(&path)
        .to_string()
}
