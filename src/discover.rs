use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::AuditError;

pub(crate) fn discover_sources(root: &Path) -> Result<Vec<PathBuf>, AuditError> {
    let mut files = Vec::new();
    walk_directory(root, Path::new(""), &mut files)?;
    files.sort();
    Ok(files)
}

fn walk_directory(
    root: &Path,
    relative_directory: &Path,
    files: &mut Vec<PathBuf>,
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
                walk_directory(root, &relative_path, files)?;
            }
        } else if file_type.is_file() && is_rust_source(&relative_path) {
            files.push(relative_path);
        }
    }

    Ok(())
}

fn is_rust_source(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == OsStr::new("rs"))
}
