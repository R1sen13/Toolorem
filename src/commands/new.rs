use std::path::PathBuf;

use crate::commands::templates::{CreateProject, ProjectFactory};
use crate::logs;
use crate::parser::flags::new_flags::TypeOfProject;

pub fn execute(
    name: String,
    path: Option<PathBuf>,
    template: Option<TypeOfProject>,
) -> Result<(), std::io::Error> {
    let base_path = path.unwrap_or_else(|| PathBuf::from("."));
    let project_path = base_path.join(&name);
    let project_template = template.unwrap_or(TypeOfProject::React);
    logs::log(&format!(
        "Starting the creation of {:?} project\nName of project: {}\nPath of the project: {}",
        project_template,
        String::from(&name),
        project_path.display()
    ));

    if project_path.exists() {
        logs::warn(&format!(
            "The current path '{}' already exists",
            project_path.display()
        ));
        return Ok(());
    }

    ProjectFactory.create(project_template, &name, &base_path)?;

    logs::log(&format!(
        "Project has been created in '{}'",
        std::fs::canonicalize(&project_path)?.display()
    ));

    Ok(())
}
