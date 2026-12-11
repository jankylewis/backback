//! Which folder a file argument opens (BBEOD33): the nearest folder holding
//! a solution. The walk never reaches the home folder and ends at a git
//! root.

use std::path::{Path, PathBuf};

/// The folders a file in `folder` may root at, nearest first: `folder` and
/// its parents, up to and with the first git root, never the home folder or
/// above it.
pub(crate) fn walk(folder: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for dir in folder.ancestors() {
        if home.is_some_and(|home: &Path| dir == home) || dir.as_os_str().is_empty() {
            break;
        }
        dirs.push(dir.to_path_buf());
        if dir.join(".git").exists() {
            break;
        }
    }
    dirs
}

/// The folder a `file` argument opens: the nearest one in the walk that
/// holds a solution; None: its own folder.
pub(crate) fn project_root(file: &Path, home: Option<&Path>) -> Option<PathBuf> {
    walk(file.parent()?, home)
        .into_iter()
        .find(|dir: &PathBuf| crate::intel::bb_worker::find_solution(dir).is_some())
}
