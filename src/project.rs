use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::requirement::{Requirement, parse_yaml};

const SCHEMA: &str = "v1";

#[derive(Deserialize)]
struct Schema {
    schema: String,
}

#[derive(Deserialize)]
pub struct Config {
    pub domains: BTreeMap<String, String>,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
}

pub struct Project {
    pub config: Config,
    /// Sorted by ID.
    pub requirements: Vec<Requirement>,
    /// One message with path and reason for each file that could not be read.
    pub unreadable: Vec<String>,
}

impl Project {
    /// Loads the project that `start` lies in, from the nearest folder above that has requirements.
    pub fn load(start: &Path) -> Result<Self, String> {
        let root = start
            .ancestors()
            .map(|folder| folder.join(".requirements"))
            .find(|folder| folder.join("config.yaml").is_file())
            .ok_or("no `.requirements/config.yaml` in this folder or above")?;
        let show = |path: &Path| {
            path.strip_prefix(start)
                .unwrap_or(path)
                .display()
                .to_string()
        };

        let config_path = root.join("config.yaml");
        let config =
            read_config(&config_path).map_err(|e| format!("{}: {e}", show(&config_path)))?;

        let mut requirements = Vec::new();
        let mut unreadable = Vec::new();
        for path in requirement_files(&root).map_err(|e| format!("{}: {e}", show(&root)))? {
            match Requirement::read(&path) {
                Ok(requirement) => requirements.push(requirement),
                Err(reason) => unreadable.push(format!("{}: {reason}", show(&path))),
            }
        }
        requirements.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Project {
            config,
            requirements,
            unreadable,
        })
    }
}

fn read_config(path: &Path) -> Result<Config, String> {
    let yaml = fs::read_to_string(path).map_err(|e| e.to_string())?;
    // Checked on its own first: a newer schema may have another shape.
    let Schema { schema } = parse_yaml(&yaml)?;
    if schema != SCHEMA {
        return Err(format!(
            "schema `{schema}` is not supported, this version of reqmd knows `{SCHEMA}`"
        ));
    }
    parse_yaml(&yaml)
}

fn requirement_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for folder in fs::read_dir(root)? {
        let folder = folder?.path();
        if folder.is_dir() {
            for file in fs::read_dir(folder)? {
                let file = file?.path();
                if file.extension().is_some_and(|e| e == "md") {
                    files.push(file);
                }
            }
        }
    }
    files.sort();
    Ok(files)
}
