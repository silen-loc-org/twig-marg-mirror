use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::AuditError;

pub(crate) fn discover_sources(root: &Path) -> Result<Vec<PathBuf>, AuditError> {
    discover_files(root, FileSelection::RustSources)
}

pub(crate) fn discover_project_configs(root: &Path) -> Result<Vec<PathBuf>, AuditError> {
    discover_files(root, FileSelection::ProjectConfigs)
}

#[derive(Clone, Copy)]
enum FileSelection {
    RustSources,
    ProjectConfigs,
}

fn discover_files(root: &Path, selection: FileSelection) -> Result<Vec<PathBuf>, AuditError> {
    let mut files = Vec::new();
    walk_directory(root, Path::new(""), &mut files, selection)?;
    files.sort();
    Ok(files)
}

fn walk_directory(
    root: &Path,
    relative_directory: &Path,
    files: &mut Vec<PathBuf>,
    selection: FileSelection,
) -> Result<(), AuditError> {
    let directory = root.join(relative_directory);
    let entries = fs::read_dir(&directory).map_err(|source| AuditError::Discovery {
        path: directory.clone(),
        source,
    })?;

    for entry in entries {
        let entry = entry.map_err(|source| AuditError::Discovery {
            path: directory.clone(),
            source,
        })?;
        let file_type = entry.file_type().map_err(|source| AuditError::Discovery {
            path: entry.path(),
            source,
        })?;
        let name = entry.file_name();
        let relative_path = relative_directory.join(&name);

        if file_type.is_dir() {
            if name != OsStr::new(".git") && name != OsStr::new("target") {
                walk_directory(root, &relative_path, files, selection)?;
            }
        } else if file_type.is_file() && is_selected_file(&relative_path, selection) {
            files.push(relative_path);
        }
    }

    Ok(())
}

fn is_selected_file(path: &Path, selection: FileSelection) -> bool {
    match selection {
        FileSelection::RustSources => path
            .extension()
            .is_some_and(|extension| extension == OsStr::new("rs")),
        FileSelection::ProjectConfigs => {
            let is_manifest = path.file_name() == Some(OsStr::new("Cargo.toml"));
            let is_cargo_config = path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == OsStr::new(".cargo"))
                && matches!(
                    path.file_name(),
                    Some(name) if name == OsStr::new("config") || name == OsStr::new("config.toml")
                );
            is_manifest || is_cargo_config
        }
    }
}
