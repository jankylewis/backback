//! The Explorer's name search (BB-FEAT-123): the files and folders under the
//! root whose name holds a text, and a tree that shows only them, the
//! folders down to them and what a matched folder holds. Clearing it gives
//! back the folders the user had open.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::bb_entry::{find, find_mut, Entry};
use crate::model::{leads_to, Explorer, ExplorerError, Source};

/// Folders and files a name search never reads: build output, packages, git.
const SKIPPED: [&str; 5] = ["bin", "obj", "node_modules", ".git", ".DS_Store"];

/// The files and folders under `folder` whose name holds `text` in any
/// case: at most `cap`, in path order. Links are not followed.
#[must_use]
pub fn matching_names(folder: &Path, text: &str, cap: usize) -> Vec<PathBuf> {
    let needle: String = text.trim().to_lowercase();
    let mut found: Vec<PathBuf> = Vec::new();
    if needle.is_empty() {
        return found;
    }
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(items): Result<fs::ReadDir, std::io::Error> = fs::read_dir(&dir) else {
            continue;
        };
        for item in items.flatten() {
            let name: String = item.file_name().to_string_lossy().into_owned();
            let Ok(kind): Result<fs::FileType, std::io::Error> = item.file_type() else {
                continue;
            };
            if SKIPPED.contains(&name.as_str()) {
                continue;
            }
            if name.to_lowercase().contains(&needle) && found.len() < cap {
                found.push(item.path());
            }
            if kind.is_dir() {
                pending.push(item.path());
            }
        }
    }
    found.sort();
    found
}

/// What the tree shows while a name search stands.
#[derive(Debug, Clone)]
pub(crate) struct Filter {
    /// The tree as the user had it before the search.
    saved: Entry,
    /// The matches the tree holds.
    matched: BTreeSet<PathBuf>,
    /// The matches and every row on the way down to them.
    shown: BTreeSet<PathBuf>,
}

impl Filter {
    /// A row shows when it is a match, on the way to one, or inside a
    /// matched folder.
    pub(crate) fn shows(&self, path: &Path) -> bool {
        self.shown.contains(path)
            || path
                .ancestors()
                .skip(1)
                .any(|above: &Path| self.matched.contains(above))
    }
}

impl Explorer {
    /// The folder a name search walks: the root folder, or the solution's.
    #[must_use]
    pub fn search_folder(&self) -> PathBuf {
        match &self.source {
            Source::Folder => self.root.path.clone(),
            Source::Solution { directory, .. } => directory.clone(),
        }
    }

    /// Show only `found`, the folders down to them and what a matched folder
    /// holds, starting again from the user's own tree. Returns how many of
    /// `found` the tree holds (a solution shows only its projects' files).
    pub fn show_only(&mut self, found: &[PathBuf]) -> usize {
        let saved: Entry = self
            .filter
            .take()
            .map_or_else(|| self.root.clone(), |filter: Filter| filter.saved);
        self.root = saved.clone();
        // Folders read before files were added would hide the new ones.
        let _changed: Result<bool, ExplorerError> = self.refresh();
        let mut matched: BTreeSet<PathBuf> = BTreeSet::new();
        // The root row always stays, so the tree is never empty.
        let mut shown: BTreeSet<PathBuf> = BTreeSet::from([self.root.path.clone()]);
        for path in found {
            if let Ok(Some(way)) = self.open_to(path) {
                shown.extend(way);
                shown.insert(path.clone());
                matched.insert(path.clone());
            }
        }
        let count: usize = matched.len();
        self.filter = Some(Filter {
            saved,
            matched,
            shown,
        });
        count
    }

    /// Drop the name search: the user's tree comes back, with what changed
    /// on disk meanwhile. Returns whether a search stood.
    pub fn clear_filter(&mut self) -> bool {
        let Some(filter): Option<Filter> = self.filter.take() else {
            return false;
        };
        self.root = filter.saved;
        let _changed: Result<bool, ExplorerError> = self.refresh();
        true
    }

    /// Whether a name search stands.
    #[must_use]
    pub fn filtered(&self) -> bool {
        self.filter.is_some()
    }

    /// Open every folder down to `path`; the rows on the way, from the root,
    /// or `None` when `path` is not under the tree.
    pub(crate) fn open_to(&mut self, path: &Path) -> Result<Option<Vec<PathBuf>>, ExplorerError> {
        let mut at: PathBuf = self.root.path.clone();
        let mut way: Vec<PathBuf> = Vec::new();
        while at != path {
            way.push(at.clone());
            let entry: &Entry =
                find(&self.root, &at).ok_or_else(|| ExplorerError::NotFound(at.clone()))?;
            if !entry.expandable() {
                return Ok(None);
            }
            let children: Option<Vec<Entry>> = if entry.children.is_none() {
                Some(self.read_children(entry)?)
            } else {
                None
            };
            let target: &mut Entry =
                find_mut(&mut self.root, &at).ok_or_else(|| ExplorerError::NotFound(at.clone()))?;
            if let Some(children) = children {
                target.children = Some(children);
            }
            target.expanded = true;
            let Some(next): Option<PathBuf> = target
                .children()
                .iter()
                .find(|child: &&Entry| leads_to(child, path))
                .map(|child: &Entry| child.path.clone())
            else {
                return Ok(None);
            };
            at = next;
        }
        Ok(Some(way))
    }
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod names_tests;
