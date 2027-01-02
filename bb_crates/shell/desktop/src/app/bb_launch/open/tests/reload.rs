//! BB-BUG-107: git's `HEAD` moving under an open window reloads the project.

use std::path::PathBuf;

use gpui::{TestAppContext, VisualTestContext, Window};

use crate::intel::bb_worker::protocol::Event;
use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig};
use crate::intel::model::LoadStatus;
use crate::ExplorerView;

fn follow(rig: &Rig, vcx: &mut VisualTestContext) {
    rig.view.update_in(
        vcx,
        |v: &mut ExplorerView, window: &mut Window, cx: &mut gpui::Context<ExplorerView>| {
            crate::launch::open::reload::follow_git(v, window, cx);
        },
    );
    vcx.run_until_parked();
}

fn status(rig: &Rig, vcx: &mut VisualTestContext) -> (LoadStatus, bool, String) {
    rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        (
            v.intel.status.clone(),
            v.tests.scan == crate::tests_panel::Scan::Done,
            v.status.clone().unwrap_or_default(),
        )
    })
}

#[gpui::test]
fn a_branch_switch_restarts_roslyn_and_lists_the_tests_again(cx: &mut TestAppContext) {
    let (mut rig, vcx): (Rig, &mut VisualTestContext) = rig_with(cx, true, true, "class A {}\n");
    let head: PathBuf = rig.root.join(".git/HEAD");
    std::fs::create_dir_all(head.parent().unwrap()).unwrap();
    std::fs::write(&head, "ref: refs/heads/a\n").unwrap();
    rig.view.update(
        vcx,
        |v: &mut ExplorerView, _: &mut gpui::Context<ExplorerView>| {
            v.git_head = crate::editor::head_state(&v.root);
            v.tests.scan = crate::tests_panel::Scan::Done;
            v.tests.filter = String::from("Login").into();
        },
    );
    follow(&rig, vcx);
    assert_eq!(status(&rig, vcx).0, LoadStatus::Ready, "no move, no reload");
    std::fs::write(&head, "ref: refs/heads/b\n").unwrap();
    follow(&rig, vcx);
    let (server, listed, said): (LoadStatus, bool, String) = status(&rig, vcx);
    assert_eq!(
        server,
        LoadStatus::NoSolution,
        "Roslyn started again (no .sln here)"
    );
    assert!(!listed, "the old test list is gone");
    assert!(said.contains("git moved to b"), "{said}");
    assert!(
        rig.requests.try_recv().is_err() && rig.requests.is_closed(),
        "the old server's link was dropped"
    );
    rig.events.send(Event::Failed(String::from("old"))).unwrap();
    vcx.run_until_parked();
    assert_eq!(
        status(&rig, vcx).0,
        LoadStatus::NoSolution,
        "a late event of the old server is dropped"
    );
    let kept: String = rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        v.tests.filter.to_string()
    });
    assert_eq!(kept, "Login");
}
