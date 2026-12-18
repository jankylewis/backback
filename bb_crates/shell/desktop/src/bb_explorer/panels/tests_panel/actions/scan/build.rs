//! The Build of an out-of-date project (BB-FEAT-124, headmate 2026-12-18:
//! "no sign to know if my clicking on Build takes any effect"): while it
//! builds, its row says `Building <project>… <n>s`, counting each second,
//! and the status bar says so; when it ends, the status bar says what the
//! list found, or a failed build opens the Output box with the build's
//! output and lists its errors under the editor, as Build Solution does.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bb_testkit::SpecList;
use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::ExplorerView;

/// Mark `path` building and count its seconds on screen until it ends.
pub(crate) fn begin(
    view: &mut ExplorerView,
    path: &Path,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let Some(project): Option<&mut crate::tests_panel::model::ProjectTests> =
        view.tests.model.project_mut(path)
    else {
        return;
    };
    project.building = Some(Instant::now());
    view.status = Some(format!("Building {}...", name(path)));
    cx.notify();
    let watched: PathBuf = path.to_path_buf();
    cx.spawn_in(
        window,
        async move |view: WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let going: gpui::Result<bool> = view.update(
                cx,
                |v: &mut ExplorerView, cx: &mut Context<ExplorerView>| {
                    cx.notify();
                    v.tests.model.projects().get(&watched).is_some_and(
                        |p: &crate::tests_panel::model::ProjectTests| p.building.is_some(),
                    )
                },
            );
            if !matches!(going, Ok(true)) {
                return;
            }
        },
    )
    .detach();
}

/// The build of `path` ended with the list `result`: say how it went.
pub(crate) fn end(view: &mut ExplorerView, path: &Path, result: &Result<SpecList, String>) {
    let Some(started): Option<Instant> =
        view.tests.model.project_mut(path).and_then(
            |project: &mut crate::tests_panel::model::ProjectTests| project.building.take(),
        )
    else {
        return;
    };
    let took: u64 = started.elapsed().as_secs();
    match result {
        Ok(list) => {
            view.status = Some(format!(
                "Built {} in {took}s: {} tests listed",
                name(path),
                list.specs.len()
            ));
        }
        Err(text) => {
            view.tests.output.clone_from(text);
            view.tests.output_open = true;
            let found: Vec<crate::run::build::Issue> = crate::run::build::issues(text, &view.root);
            if found.is_empty() {
                view.status = Some(format!(
                    "Build of {} failed after {took}s: see Output",
                    name(path)
                ));
            } else {
                crate::run::build::finish(view, Ok(found));
            }
        }
    }
}

/// How long `path` has been building, for its row.
pub(crate) fn seconds(started: Instant) -> u64 {
    started.elapsed().as_secs()
}

fn name(path: &Path) -> String {
    path.file_stem()
        .map_or_else(String::new, |stem: &std::ffi::OsStr| {
            stem.to_string_lossy().into_owned()
        })
}
