use super::{ProjectBuilder, ensure_success};
use crate::logs;
use crate::helpers::absolute_path::to_display;
use std::path::Path;
use std::process::{Command, ExitStatus};

pub struct ReactBuilder;

const UNNECESSARY_FILES: [&str; 7] = [
    "public/icons.svg",
    "src/assets/vite.svg",
    "src/assets/hero.svg",
    "src/assets/react.svg",
    "src/App.css",
    "src/App.tsx",
    "README.md",
];

const UNNECESSARY_DIRS: [&str; 1] = ["src/assets"];

pub fn generate_react(name: &str, base_path: &Path) -> Result<ExitStatus, std::io::Error> {
    logs::log("Starting React initialiser");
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
    logs::log("Starting addition of scripts");
    logs::debug("Scripts:");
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
    logs::log("Removing unnecessary files");
    let project_path = std::fs::canonicalize(project_path)?;

    for file in UNNECESSARY_FILES {
        let path = project_path.join(file);

        match std::fs::remove_file(&path) {
            Ok(()) => logs::debug(&format!("Removed file '{:?}'", to_display(&path))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                logs::debug(&format!("Skipped missing file '{}'", to_display(&path)))
            }
            Err(error) => return Err(error),
        }
    }

    Ok(())
}

pub fn remove_directories(project_path: &Path) -> Result<(), std::io::Error> {
    logs::log("Removing directories");
    let project_path = std::fs::canonicalize(project_path)?;

    for dir in UNNECESSARY_DIRS {
        let path = project_path.join(dir);
        match std::fs::remove_dir_all(&path) {
            Ok(()) => {
                logs::debug(&format!("Removed directory '{}'", to_display(&path)));
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                logs::debug(&format!("Skipped missing directory '{}'", to_display(&path)));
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
        remove_directories(project_path)?;
        Ok(())
    }
}
