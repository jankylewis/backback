//! BB-BUG-004: a click on ▶ in one test's row, in a real window on real
//! dotnet, runs that test only and its row shows the verdict.

use std::path::PathBuf;

use bb_explorer::Explorer;
use bb_testkit::{Fqn, Outcome, SpecResult};
use gpui::{Entity, TestAppContext, VisualTestContext, Window, WindowAppearance};

use super::super::super::super::window_tests::{fixture, settled, wait_for};
use super::click;
use crate::ExplorerView;

mod bb_ended;

const FAILS: &str = "Sample.OutcomeSpec.Fails";
const PASSES: &str = "Sample.OutcomeSpec.Passes";

fn outcome(state: &ExplorerView, project: &PathBuf, name: &str) -> Option<Outcome> {
    let spec: Fqn = Fqn::new(name).unwrap();
    state
        .tests
        .model
        .projects()
        .get(project)
        .and_then(|tests: &crate::tests_panel::model::ProjectTests| tests.specs.get(&spec))
        .and_then(Option::as_ref)
        .map(|result: &SpecResult| result.outcome)
}

#[gpui::test]
fn play_on_one_test_runs_only_that_test_and_shows_its_verdict(cx: &mut TestAppContext) {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    let project: PathBuf = fixture(&root);
    let tree: Explorer = Explorer::open(&root).unwrap();
    let (view, vcx): (Entity<ExplorerView>, &mut VisualTestContext) =
        cx.add_window_view(|_: &mut Window, cx: &mut gpui::Context<ExplorerView>| {
            crate::launch::fresh_view(tree, (root.clone(), false), WindowAppearance::Dark, cx)
        });
    vcx.run_until_parked();
    click(vcx, "open-tests");
    click(vcx, "test-project");
    wait_for(&view, vcx, settled(&project));
    click(vcx, "test-ns-Sample");
    click(vcx, "test-class-Sample.OutcomeSpec");
    click(vcx, "test-play-Sample.OutcomeSpec.Fails");
    let ran: PathBuf = project.clone();
    wait_for(&view, vcx, move |state: &ExplorerView| {
        state.tests.busy.is_none() && outcome(state, &ran, FAILS).is_some()
    });
    view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        assert_eq!(outcome(state, &project, FAILS), Some(Outcome::Failed));
        assert_eq!(
            outcome(state, &project, PASSES),
            None,
            "only the clicked test ran"
        );
    });
}

/// BB-FEAT-127: while a test runs, its lines come into the Output box as
/// it prints them, the header shows the time and the last step, and the
/// report's whole output replaces the live lines when the run ends.
#[gpui::test]
fn a_running_test_shows_its_output_and_step_as_they_come(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): super::Rig<'_> = super::tree_window(cx);
    let handle: bb_testkit::RunHandle = bb_testkit::RunHandle::new();
    let (mine, at): (bb_testkit::RunHandle, PathBuf) = (handle.clone(), project.clone());
    vcx.update(|window: &mut Window, cx: &mut gpui::App| {
        view.update(
            cx,
            |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
                (v.tests.busy, v.tests.stop) = (Some(at), Some(mine.clone()));
                crate::tests_panel::actions::live::watch(v, mine, window, cx);
            },
        );
    });
    handle.push_line("[step] Step 1: open the page");
    handle.push_line("loading 3 rows");
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    vcx.run_until_parked();
    let (header, output, open): (String, String, bool) =
        view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
            (
                v.tests.live.header(),
                v.tests.output.clone(),
                v.tests.output_open,
            )
        });
    assert_eq!(header, "Running 0s · Step 1: open the page");
    assert_eq!(output, "[step] Step 1: open the page\nloading 3 rows\n");
    assert!(open, "the Output box opened on its own");
    assert!(
        vcx.debug_bounds("tests-live").is_some(),
        "the header shows it"
    );
    ends_with_the_report(&view, vcx, &project);
}

/// The run ends with a report: the live lines and step clear.
fn ends_with_the_report(
    view: &Entity<ExplorerView>,
    vcx: &mut VisualTestContext,
    project: &std::path::Path,
) {
    let report: bb_testkit::RunReport = bb_testkit::RunReport {
        leaves: Vec::new(),
        exit_code: Some(0),
        elapsed: std::time::Duration::ZERO,
        stdout: String::from("whole output\n"),
        stderr: String::new(),
    };
    view.update(
        vcx,
        |v: &mut ExplorerView, _: &mut gpui::Context<ExplorerView>| {
            crate::tests_panel::actions::live::finish(v, &[(project.to_path_buf(), Ok(report))]);
            (v.tests.busy, v.tests.stop) = (None, None);
        },
    );
    let (cleared, step): (String, Option<String>) = view
        .read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
            (v.tests.output.clone(), v.tests.live.step.clone())
        });
    assert_eq!(
        (cleared.as_str(), step),
        ("", None),
        "the report's output takes its place"
    );
}
