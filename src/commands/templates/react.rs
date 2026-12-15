use super::{ProjectBuilder, ensure_success};
use crate::logs;
use std::path::Path;
use std::process::{Command, ExitStatus};

pub struct ReactBuilder;

const UNNECESSARY_FILES: [&str; 7] = [
    "public/icons.svg",
    "public/vite.svg",
    "src/assets/react.svg",
    "src/App.css",
    "src/App.jsx",
    "src/App.tsx",
    "README.md",
];

pub fn generate_react(name: &str, base_path: &Path) -> Result<ExitStatus, std::io::Error> {
    logs::debug("Starting React initialiser");
    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };

    Command::new(npm)
        .args([
            "create",
            "vite@latest",
            name,
            "--",
            "--template",
            "react-ts",
            "--no-interactive",
            "--no-eslint",
        ])
        .current_dir(base_path)
        .status()
}

pub fn add_scripts(package_path: &Path) -> Result<(), std::io::Error> {
    logs::debug("Starting addition of scripts\nScritps:");
    let content = std::fs::read_to_string(package_path)?;

    let mut package: serde_json::Value = serde_json::from_str(&content)?;

    let scripts = package
        .get_mut("scripts")
        .and_then(|scripts| scripts.as_object_mut())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "package.json does not contain scripts",
            )
        })?;

    logs::debug("Added 'lint:fix'");
    scripts.insert(
        "lint:fix".to_string(),
        serde_json::Value::String("oxlint --fix".to_string()),
    );

    logs::debug("Added 'format:fix'");
    scripts.insert(
        "format:fix".to_string(),
        serde_json::Value::String("prettier --write .".to_string()),
    );

    logs::debug("Added 'check'");
    scripts.insert(
        "check".to_string(),
        serde_json::Value::String("npm run lint && npm run format".to_string()),
    );

    logs::debug("Added 'fix'");
    scripts.insert(
        "fix".to_string(),
        serde_json::Value::String("npm run lint:fix && npm run format:fix".to_string()),
    );

    let formatted = serde_json::to_string_pretty(&package)?;

    std::fs::write(package_path, formatted)?;
    logs::debug("Package.json written");

    Ok(())
}

pub fn remove_files(project_path: &Path) -> Result<(), std::io::Error> {
    logs::debug("Removing unnecessary files");

    for file in UNNECESSARY_FILES {
        let path = project_path.join(file);

        match std::fs::remove_file(&path) {
            Ok(()) => logs::debug(&format!("Removed {}", path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                logs::debug(&format!("Skipped missing file {}", path.display()))
            }
            Err(error) => return Err(error),
        }
    }

    Ok(())
}

impl ProjectBuilder for ReactBuilder {
    fn build(
        &self,
        name: &str,
        base_path: &Path,
        package_path: &Path,
    ) -> Result<(), std::io::Error> {
        let status = generate_react(name, base_path)?;
        ensure_success(name, status)?;
        add_scripts(package_path)?;

        let project_path = package_path.parent().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Could not resolve generated project directory",
            )
        })?;
        remove_files(project_path)?;

        Ok(())
    }
}
