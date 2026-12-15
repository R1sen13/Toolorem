pub mod nest;
pub mod react;

use std::path::Path;
use std::process::ExitStatus;

use crate::parser::flags::new_flags::TypeOfProject;

use self::nest::NestBuilder;
use self::react::ReactBuilder;

pub trait ProjectBuilder {
    fn build(
        &self,
        name: &str,
        base_path: &Path,
        package_path: &Path,
    ) -> Result<(), std::io::Error>;
}

pub trait CreateProject {
    fn create(
        &self,
        project_type: TypeOfProject,
        name: &str,
        base_path: &Path,
    ) -> Result<(), std::io::Error>;
}

pub struct ProjectFactory;

impl CreateProject for ProjectFactory {
    fn create(
        &self,
        project_type: TypeOfProject,
        name: &str,
        base_path: &Path,
    ) -> Result<(), std::io::Error> {
        let project_path = base_path.join(name);
        let package_path = project_path.join("package.json");

        match project_type {
            TypeOfProject::React => ReactBuilder.build(name, base_path, &package_path),
            TypeOfProject::NestJs => NestBuilder.build(name, base_path, &package_path),
        }
    }
}

pub fn ensure_success(name: &str, status: ExitStatus) -> Result<(), std::io::Error> {
    if status.success() {
        return Ok(());
    }

    crate::logs::error(&format!("Project {name} was not initialised!"));
    Err(std::io::Error::other(
        "Node package manager could not run the command",
    ))
}
