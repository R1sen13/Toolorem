use std::path::Path;

const WINDOWS_PREFIX: &str = "\\\\?\\";

pub fn to_display(path: &Path) -> String {
    let path = path.display().to_string();

    path.strip_prefix(WINDOWS_PREFIX)
        .unwrap_or(&path)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn removes_windows_verbatim_prefix() {
        let path = Path::new(r"\\?\C:\projects\toolorem");

        assert_eq!(to_display(path), r"C:\projects\toolorem");
    }

    #[test]
    fn keeps_normal_path_unchanged() {
        let path = Path::new(r"C:\projects\toolorem");

        assert_eq!(to_display(path), r"C:\projects\toolorem");
    }
}
