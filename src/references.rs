use std::collections::BTreeSet;
use std::path::Path;
use std::{fs, io};

use crate::check::{without_hyphen, wrong_name};
use crate::project::Project;
use crate::requirement::{Id, ids_in};

/// Returns one message with path and line for each wrong ID in the paths listed under `references`.
pub fn run(project: &Project) -> Vec<String> {
    let mut problems = Vec::new();
    for listed in &project.config.references {
        // It would stand for the whole project.
        if listed.trim().is_empty() {
            problems.push(format!(
                "{}: an entry in `references` is empty",
                project.config_path
            ));
            continue;
        }
        if let Err(e) = search(project, &project.folder.join(listed), &mut problems) {
            problems.push(format!(
                "{}: `{listed}` in `references` cannot be read: {e}",
                project.config_path
            ));
        }
    }
    problems
}

fn search(project: &Project, path: &Path, problems: &mut Vec<String>) -> io::Result<()> {
    if !path.is_dir() {
        let content = fs::read(path)?;
        let is_binary = content.contains(&0);
        if !is_binary {
            problems.extend(wrong_ids(project, path, &String::from_utf8_lossy(&content)));
        }
        return Ok(());
    }
    let mut entries = fs::read_dir(path)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let is_hidden = entry.file_name().to_string_lossy().starts_with('.');
        // A symbolic link could lead back to a folder above and never end.
        if is_hidden || entry.file_type()?.is_symlink() {
            continue;
        }
        let path = entry.path();
        if let Err(e) = search(project, &path, problems) {
            problems.push(format!("{}: {e}", project.shown(&path)));
        }
    }
    Ok(())
}

fn wrong_ids(project: &Project, path: &Path, content: &str) -> Vec<String> {
    let shown_path = project.shown(path);
    let mut problems = Vec::new();
    for (number, line) in (1..).zip(content.lines()) {
        let named: BTreeSet<Id> = ids_in(line).collect();
        let wrong = named.iter().filter_map(|id| wrong_name(project, id));
        let reasons = wrong.chain(without_hyphen(project, line));
        problems.extend(reasons.map(|reason| format!("{shown_path}:{number}: {reason}")));
    }
    problems
}
