//! BB-BUG-107: a branch switch or a pull under an open window left Roslyn
//! and the TESTS list on the old code until a restart. Each disk check now
//! reads git's `HEAD`; when it moved, the project reloads: the Explorer and
//! the clean tabs take the disk (as every check does), Roslyn starts again
//! on the new code, and TESTS lists again. C# > Reload Project does the same
//! by hand.

use gpui::{Context, Window};

use crate::intel::model::LoadStatus;
use crate::tests_panel::{Side, TestsState};
use crate::ExplorerView;

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct ReloadProject;

impl ExplorerView {
    pub(crate) fn reload_project(
        &mut self,
        _: &ReloadProject,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.git_head = crate::editor::head_state(&self.root);
        reload(self, window, cx);
        self.status = Some(String::from("Project reloaded"));
    }
}

/// Reload when git's `HEAD` moved since the last look.
pub(crate) fn follow_git(
    view: &mut ExplorerView,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let now: Option<String> = crate::editor::head_state(&view.root);
    if now == view.git_head {
        return;
    }
    view.git_head = now;
    reload(view, window, cx);
    view.status = Some(format!(
        "git moved to {}: project reloaded",
        view.branch.as_deref().unwrap_or("another commit")
    ));
}

/// Take the disk, start Roslyn again and list the tests again; a test run
/// in progress keeps its list.
fn reload(view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>) {
    view.branch = crate::editor::current_branch(&view.root);
    crate::editor::reload_changed(view, window, cx);
    // Dropping the link ends the old server, and its late events are
    // dropped; restart starts a new one.
    view.link = None;
    view.intel.server = view.intel.server.wrapping_add(1);
    view.intel.server_gone(LoadStatus::Stopped);
    crate::intel::glue::restart(view, window, cx);
    if view.tests.busy.is_none() {
        let side: Side = view.tests.side;
        let filter: crate::quick_open::TextLine = std::mem::take(&mut view.tests.filter);
        let category: crate::quick_open::TextLine = std::mem::take(&mut view.tests.category);
        let pane: crate::tests_panel::OutputPane = std::mem::take(&mut view.tests.pane);
        view.tests = TestsState::new();
        view.tests.pane = pane;
        view.tests.filter = filter;
        view.tests.category = category;
        if side == Side::Tests {
            crate::tests_panel::open(view, window, cx);
        }
    }
    cx.notify();
}
