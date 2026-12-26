use super::ProjectBuilder;
use crate::helpers::absolute_path::to_display;
use crate::helpers::ensure_command_success::ensure_command_success;
use crate::logs;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};

pub struct NestBuilder;

const UNNECESSARY_FILES: [&str; 4] = [
    "src/app.controller.spec.ts",
    "test/app.e2e-spec.ts",
    "test/jest-e2e.json",
    "README.md",
];

const UNNECESSARY_DIRS: [&str; 1] = ["test"];

pub fn generate_nest(name: &str, base_path: &Path) -> Result<ExitStatus, std::io::Error> {
    logs::log("Starting NestJs initialiser");
    let npx = if cfg!(windows) { "npx.cmd" } else { "npx" };

    let status = Command::new(npx)
        .args([
            "@nestjs/cli",
            "new",
            name,
            "--package-manager",
            "npm",
            "--skip-git",
        ])
        .current_dir(base_path)
        .status()?;

    ensure_command_success(
        &status,
        String::from(format!(
            "npx @nestjs/cli new {} --package-manager npm --skip-git",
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

    logs::debug("Added 'lint:fix'");
    scripts.insert(
        "lint:fix".to_string(),
        serde_json::Value::String("oxlint --type-aware src/ --fix".to_string()),
    );

    logs::debug("Added 'lint'");
    scripts.insert(
        "lint".to_string(),
        serde_json::Value::String("oxlint --type-aware src/".to_string()),
    );

    logs::debug("Added 'format'");
    scripts.insert(
        "format".to_string(),
        serde_json::Value::String("prettier --check \"src/**/*.ts\"".to_string()),
    );

    logs::debug("Added 'format:fix'");
    scripts.insert(
        "format:fix".to_string(),
        serde_json::Value::String("prettier --write \"src/**/*.ts\"".to_string()),
    );

    logs::debug("Added 'check'");
    scripts.insert(
        "check".to_string(),
        serde_json::Value::String("npm run lint && npm run format && npm run test".to_string()),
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
    logs::log("Removing files");
    let project_path = std::fs::canonicalize(project_path)?;

    for file in UNNECESSARY_FILES {
        let path = project_path.join(file);

        match std::fs::remove_file(&path) {
            Ok(()) => {
                logs::debug(&format!("Removed file {}", to_display(&path)));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                logs::debug(&format!("Skipped missing file '{}'", to_display(&path)));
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
            Ok(()) => logs::debug(&format!("Removed directory {}", to_display(&path))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                logs::debug(&format!("Skipped directory '{}'", to_display(&path)));
            }
            Err(error) => return Err(error),
        }
    }

    Ok(())
}

pub fn prettier_cfg(project_path: &Path) -> Result<(), std::io::Error> {
    logs::log("Prettier initialization");

    let prettier_path = project_path.join(".prettierrc");
    let prettier_ignore_path = project_path.join(".prettierignore");

    fs::write(
        &prettier_path,
        "{\n\t\"semi\": true,\n\t\"singleQuote\": true,\n\t\"trailingComma\": \"all\",\n\t\"printWidth\": 100\n}",
    )?;
    fs::write(&prettier_ignore_path, "node_modules\ndist\n.env\n.env.*\n")?;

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

impl ProjectBuilder for NestBuilder {
    fn build(
        &self,
        name: &str,
        base_path: &Path,
        package_path: &Path,
    ) -> Result<(), std::io::Error> {
        generate_nest(name, base_path)?;
        add_scripts(package_path)?;

        let project_path = package_path.parent().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Could not resolve generated project directory",
            )
        })?;

        remove_files(project_path)?;
        remove_directories(project_path)?;

        prettier_cfg(project_path)?;
        install_husky(project_path)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn creates_prettier_configuration() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let directory = std::env::temp_dir().join(format!("toolorem-prettier-test-{suffix}"));

        std::fs::create_dir_all(&directory).unwrap();

        prettier_cfg(&directory).unwrap();

        let config_path = directory.join(".prettierrc");
        let ignore_path = directory.join(".prettierignore");

        assert!(config_path.exists());
        assert!(ignore_path.exists());

        let config = std::fs::read_to_string(config_path).unwrap();
        let ignore = std::fs::read_to_string(ignore_path).unwrap();

        assert!(config.contains("\"singleQuote\": true"));
        assert!(config.contains("\"printWidth\": 100"));
        assert!(ignore.contains(".env"));
        assert!(ignore.contains("dist"));

        std::fs::remove_dir_all(directory).unwrap();
    }
}
