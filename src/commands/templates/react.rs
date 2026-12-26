use super::ProjectBuilder;
use crate::helpers::absolute_path::to_display;
use crate::helpers::ensure_command_success::ensure_command_success;
use crate::logs;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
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

    let status = Command::new(npm)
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
        .status()?;

    ensure_command_success(
        &status,
        String::from(format!(
            "npm create vite@latest {} -- --template react-ts --no-interactive --no-eslint",
            name
        )),
    )?;
    Ok(status)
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

    logs::debug("Added 'lint'");
    scripts.insert(
        "lint".to_string(),
        serde_json::Value::String("oxlint".to_string()),
    );

    logs::debug("Added 'format'");
    scripts.insert(
        "format".to_string(),
        serde_json::Value::String("prettier --check .".to_string()),
    );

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
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                logs::debug(&format!(
                    "Skipped missing directory '{}'",
                    to_display(&path)
                ));
            }
            Err(error) => return Err(error),
        }
    }

    Ok(())
}

pub fn install_prettier(project_path: &Path) -> Result<(), std::io::Error> {
    logs::log("Installing prettier");

    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };

    let status = Command::new(npm)
        .args(["install", "--save-dev", "--save-exact", "prettier"])
        .current_dir(project_path)
        .status()?;

    ensure_command_success(
        &status,
        String::from(format!("npm install --save-dev --save-exact prettier")),
    )?;

    let prettier_path = project_path.join(".prettierrc");
    let prettier_ignore_path = project_path.join(".prettierignore");

    fs::write(
        &prettier_path,
        "{\n\t\"semi\": true,\n\t\"singleQuote\": true,\n\t\"trailingComma\": \"all\",\n\t\"printWidth\": 100\n}",
    )?;
    fs::write(&prettier_ignore_path, "node_modules\ndist\npublic\n*.svg")?;

    Ok(())
}

pub fn install_husky(project_path: &Path) -> Result<(), std::io::Error> {
    logs::log("Starting husky initialization");

    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let npx = if cfg!(windows) { "npx.cmd" } else { "npx" };

    let mut status = Command::new(npm)
        .args(["install", "--save-dev", "husky"])
        .current_dir(&project_path)
        .status()?;
    ensure_command_success(&status, String::from("npm install --save-dev husky"))?;

    status = Command::new(npx)
        .args(["husky", "init"])
        .current_dir(&project_path)
        .status()?;
    ensure_command_success(&status, String::from("npx husky init"))?;

    let husky_config_path = PathBuf::from(project_path)
        .join(".husky")
        .join("pre-commit");

    if husky_config_path.exists() {
        fs::write(&husky_config_path, "npm run check")?;
        logs::log("Husky initialization complete");
    } else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!(
                "Husky was not initialized correctly in path: {}",
                to_display(&husky_config_path)
            ),
        ));
    }

    status = Command::new(npm)
        .args(["run", "prepare"])
        .current_dir(&project_path)
        .status()?;
    ensure_command_success(&status, String::from("npm run prepare"))?;

    Ok(())
}

impl ProjectBuilder for ReactBuilder {
    fn build(
        &self,
        name: &str,
        base_path: &Path,
        package_path: &Path,
    ) -> Result<(), std::io::Error> {
        generate_react(name, base_path)?;
        add_scripts(package_path)?;

        let project_path = package_path.parent().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Could not resolve generated project directory",
            )
        })?;

        remove_files(project_path)?;
        remove_directories(project_path)?;

        install_prettier(&project_path)?;
        install_husky(project_path)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn create_temp_package() -> (std::path::PathBuf, std::path::PathBuf) {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let directory = std::env::temp_dir().join(format!("toolorem-test-{suffix}"));

        std::fs::create_dir_all(&directory).unwrap();

        let package_path = directory.join("package.json");

        std::fs::write(
            &package_path,
            r#"{
                "scripts": {
                    "dev": "vite"
                }
            }"#,
        )
        .unwrap();

        (directory, package_path)
    }

    #[test]
    fn adds_react_scripts_to_package_json() {
        let (directory, package_path) = create_temp_package();

        add_scripts(&package_path).unwrap();

        let content = std::fs::read_to_string(&package_path).unwrap();
        let package: serde_json::Value = serde_json::from_str(&content).unwrap();

        assert_eq!(package["scripts"]["lint"].as_str(), Some("oxlint"));

        assert_eq!(
            package["scripts"]["format"].as_str(),
            Some("prettier --check .")
        );

        assert_eq!(
            package["scripts"]["check"].as_str(),
            Some("npm run lint && npm run format")
        );

        std::fs::remove_dir_all(directory).unwrap();
    }
}
