//! Bounded readback waits and their visible state on failure.

use std::time::{Duration, Instant};

use bb_lang::Tool;
use gpui::{AsyncWindowContext, WeakEntity};

use crate::intel::model::{LoadStatus, ServerStatus};
use crate::ExplorerView;

use super::state;

pub(super) fn ready(view: &ExplorerView) -> bool {
    view.intel.status == LoadStatus::Ready
}

pub(super) fn servers_ready(view: &ExplorerView) -> bool {
    ready(view)
        && side_ready(
            view.langs.langs.allows(Tool::RustAnalyzer),
            &view.rust.status,
        )
        && side_ready(view.langs.langs.allows(Tool::Pyright), &view.python.status)
}

pub(super) fn side_ready(active: bool, status: &ServerStatus) -> bool {
    !active || matches!(status, ServerStatus::Ready | ServerStatus::Missing(_))
}

/// `wait:tests`: test discovery finished with specs listed (BB-GAT-003).
pub(super) fn tests_listed(view: &ExplorerView) -> bool {
    let projects: Vec<&crate::tests_panel::model::ProjectTests> =
        view.tests.model.projects().values().collect();
    !projects.is_empty()
        && projects
            .iter()
            .all(|project: &&crate::tests_panel::model::ProjectTests| !project.loading)
        && projects
            .iter()
            .any(|project: &&crate::tests_panel::model::ProjectTests| !project.specs.is_empty())
}

pub(super) async fn pause(cx: &mut AsyncWindowContext, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}

pub(super) async fn wait_go(cx: &mut AsyncWindowContext) {
    let go: Option<std::path::PathBuf> =
        std::env::var_os("BB_KEYS_GO").map(std::path::PathBuf::from);
    let started: Instant = Instant::now();
    while started.elapsed() < Duration::from_secs(180) {
        if go
            .as_ref()
            .is_some_and(|file: &std::path::PathBuf| file.exists())
        {
            eprintln!("bb_go");
            return;
        }
        pause(cx, 50).await;
    }
    eprintln!("bb_wait timeout");
}

pub(super) async fn wait(
    view: &WeakEntity<ExplorerView>,
    cx: &mut AsyncWindowContext,
    done: fn(&ExplorerView) -> bool,
    show_state: bool,
) {
    let started: Instant = Instant::now();
    while started.elapsed() < Duration::from_secs(180) {
        let reached: bool = view
            .read_with(cx, |v: &ExplorerView, _: &gpui::App| done(v))
            .unwrap_or(true);
        if reached {
            if show_state {
                state::state(view, cx);
            }
            eprintln!("bb_wait_ms={}", started.elapsed().as_millis());
            return;
        }
        let failed: bool = show_state
            && view
                .read_with(cx, |v: &ExplorerView, _: &gpui::App| {
                    matches!(v.intel.status, LoadStatus::Failed(_) | LoadStatus::Stopped)
                })
                .unwrap_or(false);
        if failed {
            state::state(view, cx);
            eprintln!("bb_wait failed");
            return;
        }
        pause(cx, 50).await;
    }
    if show_state {
        state::state(view, cx);
    }
    eprintln!("bb_wait timeout");
}
