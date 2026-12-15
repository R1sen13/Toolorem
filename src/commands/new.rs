use std::path::PathBuf;

use crate::commands::templates::{CreateProject, ProjectFactory};
use crate::logs;
use crate::parser::flags::new_flags::TypeOfProject;
use crate::helpers::absolute_path::to_display;

pub fn execute(
    name: String,
    path: Option<PathBuf>,
    template: Option<TypeOfProject>,
) -> Result<(), std::io::Error> {
    let base_path = std::fs::canonicalize(path.unwrap_or_else(|| PathBuf::from(".")))?;
    let project_path = base_path.join(&name);
    let project_template = template.unwrap_or(TypeOfProject::React);
    logs::log(&format!(
        "Starting the creation of {:?} project\nName of project: {}\nPath of the project: {}",
        project_template,
        String::from(&name),
        to_display(&project_path)
    ));

    if project_path.exists() {
        logs::warn(&format!(
            "The current path '{}' already exists",
            to_display(&project_path)
        ));
        return Ok(());
    }

    ProjectFactory.create(project_template, &name, &base_path)?;

    logs::log(&format!(
        "Project has been created in '{}'",
        to_display(&project_path)
    ));

    Ok(())
}
