//! BB-BUG-117: a run says how it goes and how it ended in the status bar
//! and in the gutter, whatever panel shows.

use std::path::PathBuf;

use bb_testkit::{Fqn, Outcome, SpecResult};
use gpui::{Entity, TestAppContext, VisualTestContext, Window};

use super::super::click;
use crate::tests_panel::ended::{of_reports, Ended};
use crate::ExplorerView;

fn result(name: &str, outcome: Outcome, message: Option<&str>) -> SpecResult {
    SpecResult {
        fqn: Fqn::new(name).unwrap(),
        outcome,
        duration: std::time::Duration::from_secs(14),
        message: message.map(str::to_owned),
        stack: None,
    }
}

fn ran(name: &str, outcome: Outcome, message: Option<&str>) -> bb_testkit::Leaf {
    bb_testkit::Leaf::Ran(result(&format!("N.C.{name}"), outcome, message))
}

fn report(leaves: Vec<bb_testkit::Leaf>) -> bb_testkit::RunReport {
    bb_testkit::RunReport {
        leaves,
        exit_code: Some(0),
        elapsed: std::time::Duration::from_secs(125),
        stdout: String::new(),
        stderr: String::new(),
    }
}

/// BB-BUG-117: what the status bar says for each way a run ends; only a run
/// whose every test gave a result and none failed is green.
#[test]
fn every_end_of_a_run_is_said() {
    use bb_testkit::{Leaf, Verdict};
    let cases: Vec<(Vec<Leaf>, Verdict, &str, &str)> = vec![
        (
            vec![ran("A", Outcome::Passed, None)],
            Verdict::Pass,
            "Passed · 14 s",
            "",
        ),
        (
            vec![ran("B", Outcome::Failed, Some("\n  No row\n at x"))],
            Verdict::Fail,
            "Failed · 14 s",
            "No row",
        ),
        (
            vec![ran("S", Outcome::NotExecuted, None)],
            Verdict::Skip,
            "Skipped · 14 s",
            "",
        ),
        (
            vec![
                ran("A", Outcome::Passed, None),
                ran("B", Outcome::Failed, Some("\n  No row\n at x")),
                ran("S", Outcome::NotExecuted, None),
            ],
            Verdict::Fail,
            "1 failed, 1 passed, 1 skipped · 2 min 5 s",
            "No row",
        ),
        (
            vec![
                ran("A", Outcome::Passed, None),
                Leaf::Missing(Fqn::new("N.C.M").unwrap()),
            ],
            Verdict::Fail,
            "No result",
            "N.C.M",
        ),
        (Vec::new(), Verdict::Fail, "No test ran", ""),
    ];
    for (leaves, verdict, head, why) in cases {
        let ended: Ended = of_reports(&[(PathBuf::from("T.csproj"), Ok(report(leaves)))], false);
        assert_eq!(
            (ended.verdict, ended.head.as_str(), ended.why.as_str()),
            (verdict, head, why)
        );
    }
}

/// A run that broke says why, and a stopped one is not red.
#[test]
fn a_broken_and_a_stopped_run_are_said() {
    use bb_testkit::Verdict;
    let broken: Ended = of_reports(&[(PathBuf::new(), Err("CS1002\nmore".to_owned()))], false);
    assert_eq!(
        (broken.verdict, broken.why.as_str()),
        (Verdict::Fail, "CS1002")
    );
    assert_eq!(of_reports(&[], true).head, "Stopped");
}

/// The last of 200 tests.
const LAST: &str = "Sample.Auth.OutcomeSpec.Passes199";

/// [`LAST`] is running, EXPLORER is open, and in TESTS it is filtered out
/// and folded away.
fn begun(view: &Entity<ExplorerView>, vcx: &mut VisualTestContext, project: &std::path::Path) {
    let many: Vec<String> = (0..200)
        .map(|n: usize| format!("Sample.Auth.OutcomeSpec.Passes{n:03}"))
        .collect();
    let names: Vec<&str> = many.iter().map(String::as_str).collect();
    view.update(
        vcx,
        |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            v.tests.model.merge(project, super::super::listing(&names));
            v.tests.opened.clear();
            v.tests.filter = String::from("nothing like it").into();
            v.tests.side = crate::tests_panel::Side::Files;
            let one: bb_testkit::Selection = bb_testkit::Selection {
                specs: vec![Fqn::new(LAST).unwrap()],
                category: None,
            };
            let _handle: bb_testkit::RunHandle = v.tests.begin_run(&[(project.to_path_buf(), one)]);
            cx.notify();
        },
    );
    vcx.run_until_parked();
}

/// BB-BUG-117: with EXPLORER open and the output pane off, a run shows in
/// the status bar while it goes and when it ends; a click opens TESTS at
/// the test, though a filter hid it, its groups were folded and it was far
/// down the list.
#[gpui::test]
fn a_run_from_the_editor_says_its_result_and_a_click_finds_the_test(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): super::super::Rig<'_> = super::super::tree_window(cx);
    begun(&view, vcx, &project);
    assert!(super::super::shown(vcx, "run-result"), "while it runs");
    let long: String = "Expected the project list ".repeat(40);
    let leaf: bb_testkit::Leaf = bb_testkit::Leaf::Ran(result(LAST, Outcome::Failed, Some(&long)));
    let reports: Vec<(PathBuf, Result<bb_testkit::RunReport, String>)> =
        vec![(project.clone(), Ok(report(vec![leaf])))];
    vcx.update(|window: &mut Window, cx: &mut gpui::App| {
        view.update(
            cx,
            |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
                crate::tests_panel::actions::apply_reports(v, reports, window, cx);
            },
        );
    });
    vcx.run_until_parked();
    let window: gpui::Size<gpui::Pixels> =
        vcx.update(|window: &mut Window, _: &mut gpui::App| window.viewport_size());
    let said: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("run-result").unwrap();
    assert!(
        said.right() < window.width,
        "a long error stays inside: {said:?}"
    );
    click(vcx, "run-result");
    vcx.run_until_parked();
    let row: gpui::Bounds<gpui::Pixels> = vcx
        .debug_bounds("test-spec-Sample.Auth.OutcomeSpec.Passes199")
        .expect("TESTS shows the test");
    let rows: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("test-rows").unwrap();
    assert!(
        row.top() >= rows.top() && row.bottom() <= rows.bottom(),
        "in sight: {row:?} in {rows:?}"
    );
}

/// BB-BUG-117: the gutter's ▶ takes the last verdict, the worst of a
/// parameterised test's cases, and ◌ while the test runs.
#[gpui::test]
fn the_gutter_shows_the_last_verdict(cx: &mut TestAppContext) {
    use crate::tests_panel::said::gutter;
    let (_dir, project, view, vcx): super::super::Rig<'_> = super::super::tree_window(cx);
    view.update(
        vcx,
        |v: &mut ExplorerView, _: &mut gpui::Context<ExplorerView>| {
            let counts: Option<(PathBuf, Fqn)> = Some((
                project.clone(),
                Fqn::new("Sample.Auth.OutcomeSpec.Counts(1)").unwrap(),
            ));
            assert_eq!(gutter(v, None).0, "▶");
            assert_eq!(gutter(v, counts.as_ref()).0, "▶");
            for (case, outcome, sign) in [
                ("Sample.Auth.OutcomeSpec.Counts(1)", Outcome::Passed, "✓"),
                ("Sample.Auth.OutcomeSpec.Counts(2)", Outcome::Failed, "✕"),
            ] {
                v.tests.model.record(&project, result(case, outcome, None));
                assert_eq!(gutter(v, counts.as_ref()).0, sign);
            }
            let _handle: bb_testkit::RunHandle = v
                .tests
                .begin_run(&[(project.clone(), bb_testkit::Selection::default())]);
            assert_eq!(gutter(v, counts.as_ref()).0, "◌");
        },
    );
}
