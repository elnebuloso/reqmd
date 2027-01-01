use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::Error;
use serde::{Deserialize, Deserializer};

use crate::requirement::{Requirement, parse_yaml, refuse_conflict};

const SCHEMA: &str = "v1";

#[derive(Deserialize)]
struct Schema {
    schema: String,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(rename = "schema")]
    _schema: String,
    #[serde(deserialize_with = "sentences")]
    pub kinds: BTreeMap<String, String>,
    #[serde(deserialize_with = "sentences")]
    pub domains: BTreeMap<String, String>,
    #[serde(default, deserialize_with = "sentences")]
    pub tags: BTreeMap<String, String>,
    /// Files and folders outside of `.requirements` in which IDs are checked.
    #[serde(default)]
    pub references: Vec<String>,
}

/// Reads a missing sentence as an empty one, so that `check` can name the entry.
fn sentences<'de, D: Deserializer<'de>>(list: D) -> Result<BTreeMap<String, String>, D::Error> {
    let entries: Option<BTreeMap<String, Option<String>>> = Option::deserialize(list)?;
    let entries = entries.ok_or(D::Error::custom(
        "this list has no entries, add one or write `{}`",
    ))?;
    let filled = entries.into_iter().map(|(k, s)| (k, s.unwrap_or_default()));
    Ok(filled.collect())
}

#[derive(Clone)]
pub struct Project {
    /// The folder that holds `.requirements`.
    pub folder: PathBuf,
    start: PathBuf,
    pub config_path: String,
    pub config: Config,
    /// Sorted by ID.
    pub requirements: Vec<Requirement>,
    /// One message with path and reason for each file that could not be read.
    pub unreadable: Vec<String>,
}

impl Project {
    /// Loads the project that `start` lies in, from the nearest folder above that has requirements.
    pub fn load(start: &Path) -> Result<Self, String> {
        let root = find_root(start).ok_or(
            "no `.requirements/config.yaml` in this folder or above, set up a project with `reqmd init`",
        )?;
        let show = |path: &Path| shown_from(start, path);

        let config_path = root.join("config.yaml");
        let config =
            read_config(&config_path).map_err(|e| format!("{}: {e}", show(&config_path)))?;

        let mut requirements = Vec::new();
        let mut unreadable = Vec::new();
        for path in requirement_files(&root).map_err(|e| format!("{}: {e}", show(&root)))? {
            let shown_path = show(&path);
            let result = if path.parent().and_then(Path::parent) == Some(&root) {
                Requirement::read(&path, &shown_path)
            } else {
                Err("the file has to lie directly in the folder of its kind".to_string())
            };
            match result {
                Ok(requirement) => requirements.push(requirement),
                Err(reason) => unreadable.push(format!("{shown_path}: {reason}")),
            }
        }
        requirements.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Project {
            folder: root.parent().unwrap_or(start).to_path_buf(),
            start: start.to_path_buf(),
            config_path: show(&config_path),
            config,
            requirements,
            unreadable,
        })
    }

    /// The path to name in messages.
    pub fn shown(&self, path: &Path) -> String {
        shown_from(&self.start, path)
    }
}

fn shown_from(start: &Path, path: &Path) -> String {
    path.strip_prefix(start)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// The nearest `.requirements` in `start` or above.
pub fn find_root(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|folder| folder.join(".requirements"))
        .find(|folder| folder.join("config.yaml").is_file())
}

fn read_config(path: &Path) -> Result<Config, String> {
    let yaml = fs::read_to_string(path).map_err(|e| e.to_string())?;
    refuse_conflict(&yaml)?;
    // Checked on its own first: a newer schema may have another shape.
    let Schema { schema } = parse_yaml(&yaml)?;
    if schema != SCHEMA {
        return Err(format!(
            "schema `{schema}` is not supported, this version of reqmd knows `{SCHEMA}`"
        ));
    }
    parse_yaml(&yaml)
}

fn requirement_files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            files.append(&mut requirement_files(&path)?);
        } else if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}
