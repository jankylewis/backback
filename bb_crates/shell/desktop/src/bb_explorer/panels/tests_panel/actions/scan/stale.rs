//! Whether a listed project's last build is older than its sources
//! (BB-BUG-105): a branch switch writes specs the listed assembly never had,
//! and the rows, which come from that assembly, cannot show them.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::tests_panel::model::ProjectTests;
use crate::ExplorerView;

/// Whether a `.cs` file under `dir` changed after `assembly` was written;
/// `others` are the folders of the projects inside `dir`, left out with bin
/// and obj. A missing assembly is not stale: listing builds it.
pub(crate) fn stale(dir: &Path, assembly: &Path, others: &[PathBuf]) -> bool {
    let Ok(built): Result<SystemTime, std::io::Error> =
        fs::metadata(assembly).and_then(|meta: fs::Metadata| meta.modified())
    else {
        return false;
    };
    let mut pending: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        let Ok(entries): Result<fs::ReadDir, std::io::Error> = fs::read_dir(&next) else {
            continue;
        };
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            let Ok(kind): Result<fs::FileType, std::io::Error> = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if !super::skip_directory(&path) && !others.contains(&path) {
                    pending.push(path);
                }
            } else if kind.is_file() && newer_source(&entry, &path, built) {
                return true;
            }
        }
    }
    false
}

fn newer_source(entry: &fs::DirEntry, path: &Path, built: SystemTime) -> bool {
    path.extension()
        .is_some_and(|ext: &std::ffi::OsStr| ext == "cs")
        && entry
            .metadata()
            .and_then(|meta: fs::Metadata| meta.modified())
            .is_ok_and(|changed: SystemTime| changed > built)
}

/// Mark, in the background, each listed project whose sources changed after
/// its last build.
pub(crate) fn check(view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>) {
    let all: Vec<PathBuf> = view.tests.model.projects().keys().cloned().collect();
    let listed: Vec<(PathBuf, PathBuf)> = view
        .tests
        .model
        .projects()
        .iter()
        .filter_map(|(path, project): (&PathBuf, &ProjectTests)| {
            Some((path.clone(), project.assembly.clone()?))
        })
        .collect();
    if listed.is_empty() {
        return;
    }
    let job: gpui::Task<Vec<(PathBuf, bool)>> = cx
        .background_executor()
        .spawn(async move { marks(&all, listed) });
    cx.spawn_in(
        window,
        async move |view: WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext| {
            let found: Vec<(PathBuf, bool)> = job.await;
            view.update_in(
                cx,
                |view: &mut ExplorerView, _: &mut Window, cx: &mut Context<ExplorerView>| {
                    for (path, stale) in found {
                        if let Some(project) = view.tests.model.project_mut(&path) {
                            project.stale = stale;
                        }
                    }
                    cx.notify();
                },
            )
            .ok();
        },
    )
    .detach();
}

fn marks(all: &[PathBuf], listed: Vec<(PathBuf, PathBuf)>) -> Vec<(PathBuf, bool)> {
    listed
        .into_iter()
        .map(|(path, assembly): (PathBuf, PathBuf)| {
            let dir: &Path = path.parent().unwrap_or(Path::new("."));
            let others: Vec<PathBuf> = all
                .iter()
                .filter_map(|other: &PathBuf| other.parent())
                .filter(|inner: &&Path| *inner != dir && inner.starts_with(dir))
                .map(Path::to_path_buf)
                .collect();
            let stale: bool = stale(dir, &assembly, &others);
            (path, stale)
        })
        .collect()
}
