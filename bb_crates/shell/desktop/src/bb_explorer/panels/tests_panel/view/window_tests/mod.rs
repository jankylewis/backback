use std::path::{Path, PathBuf};

use crate::launch::open::watchdog::{watchdog, Watchdog};
use crate::ExplorerView;
use bb_explorer::Explorer;
use bb_testkit::Outcome;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, Window, WindowAppearance};

fn write_fixture(root: &Path) -> PathBuf {
    let project: PathBuf = root.join("Tests.csproj");
    std::fs::write(&project, r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net10.0</TargetFramework><IsTestProject>true</IsTestProject></PropertyGroup><ItemGroup><PackageReference Include="Microsoft.NET.Test.Sdk" Version="17.14.1" /><PackageReference Include="NUnit" Version="4.6.1" /><PackageReference Include="NUnit3TestAdapter" Version="5.0.0" /></ItemGroup></Project>"#).unwrap();
    std::fs::write(root.join("OutcomeSpec.cs"), "using NUnit.Framework;\nnamespace Sample;\npublic class OutcomeSpec {\n[Test] public void Passes() => Assert.Pass();\n[Test] public void Fails() => Assert.Fail(\"failure\");\n}\n").unwrap();
    project
}

pub(super) fn fixture(root: &Path) -> PathBuf {
    let project: PathBuf = write_fixture(root);
    let mut build: std::process::Command = bb_dotnet::no_servers::command();
    build
        .current_dir(root)
        .args(["build", "Tests.csproj", "-c", "Debug", "-nologo", "-v", "q"]);
    let ran: bb_dotnet::no_servers::Ran = bb_dotnet::no_servers::run(&mut build).unwrap();
    assert!(ran.output.status.success(), "{:?}", ran.output);
    project
}

fn click(vcx: &mut VisualTestContext, selector: &'static str) {
    let bounds: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds(selector).unwrap();
    vcx.simulate_click(bounds.center(), Modifiers::default());
    vcx.run_until_parked();
}

pub(super) fn wait_for(
    view: &Entity<ExplorerView>,
    vcx: &mut VisualTestContext,
    ready: impl Fn(&ExplorerView) -> bool,
) {
    let _armed: Watchdog = watchdog("the Tests panel", std::time::Duration::from_secs(60));
    let started: std::time::Instant = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(30) {
        vcx.run_until_parked();
        if view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| ready(state)) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("test panel did not settle");
}

/// The project's row has stopped loading.
pub(super) fn settled(project: &Path) -> impl Fn(&ExplorerView) -> bool + '_ {
    move |state: &ExplorerView| {
        state
            .tests
            .model
            .projects()
            .get(project)
            .is_some_and(|tests: &crate::tests_panel::model::ProjectTests| !tests.loading)
    }
}

#[gpui::test]
fn test_panel_lists_runs_a_class_and_opens_a_failure(cx: &mut TestAppContext) {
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
    vcx.run_until_parked();
    click(vcx, "test-project");
    wait_for(&view, vcx, settled(&project));
    view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        let tests: &crate::tests_panel::model::ProjectTests =
            state.tests.model.projects().get(&project).unwrap();
        assert!(
            tests.specs.len() >= 2,
            "error={:?} loading={} projects={:?}",
            tests.error,
            tests.loading,
            state.tests.model.projects().keys().collect::<Vec<_>>()
        );
    });
    click(vcx, "test-ns-Sample"); // BB-FEAT-083: groups start folded
    click(vcx, "test-class-run");
    wait_for(&view, vcx, |state: &ExplorerView| {
        state.tests.busy.is_none()
    });
    assert_outcomes(&view, vcx, &project);
    click(vcx, "test-class-Sample.OutcomeSpec");
    click(vcx, "test-spec-Sample.OutcomeSpec.Fails");
    open_the_failure(&view, vcx);
    view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        let tab: &crate::editor::Tab = state.tabs.active_tab().unwrap();
        assert_eq!(tab.path, root.join("OutcomeSpec.cs"));
        assert_eq!(tab.document.cursor_line(), 4);
    });
}

/// The picked test's failure (not the run's output), and a click on the
/// stack frame that names its line.
fn open_the_failure(view: &Entity<ExplorerView>, vcx: &mut VisualTestContext) {
    let link: usize = view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            state.tests.output_open = false;
            cx.notify();
            let stack: String = state.tests.detail.clone().unwrap().stack.unwrap();
            let frame: Option<usize> = stack
                .lines()
                .position(|line: &str| crate::tests_panel::navigation::frame_place(line).is_some());
            // The time and message come first, on a line of their own.
            frame.unwrap() + 1
        },
    );
    vcx.run_until_parked();
    bb_output::click_start(vcx, format!("stack-link-{link}").leak());
    vcx.run_until_parked();
}

fn assert_outcomes(view: &Entity<ExplorerView>, vcx: &mut VisualTestContext, project: &Path) {
    view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        let tests: &crate::tests_panel::model::ProjectTests =
            state.tests.model.projects().get(project).unwrap();
        let outcomes: Vec<Outcome> = tests
            .specs
            .values()
            .filter_map(Option::as_ref)
            .map(|result: &bb_testkit::SpecResult| result.outcome)
            .collect();
        assert!(outcomes.contains(&Outcome::Passed));
        assert!(outcomes.contains(&Outcome::Failed));
        let counts: String = format!("{} pass=1 fail=1 skip=0 missing=0", project.display());
        let first: Option<&str> = state.tests.output.lines().next();
        assert_eq!(first, Some(counts.as_str()), "on a line of its own");
    });
}

/// The active tab's file and cursor line.
pub(super) fn at(view: &Entity<ExplorerView>, vcx: &mut VisualTestContext) -> (PathBuf, usize) {
    view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        let tab: &crate::editor::Tab = state.tabs.active_tab().unwrap();
        (tab.path.clone(), tab.document.cursor_line())
    })
}

/// A window whose Tests panel shows a failure with five stack lines: a
/// frame in `A.cs`, a framework frame, a frame in `B.cs` line 7, a `/_/`
/// frame for `B.cs` line 2, and a file not on this machine.
pub(super) fn failure_window(
    cx: &mut TestAppContext,
) -> (
    tempfile::TempDir,
    PathBuf,
    Entity<ExplorerView>,
    &mut VisualTestContext,
) {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    std::fs::write(root.join("A.cs"), "class A\n{\n}\n").unwrap();
    std::fs::write(root.join("B.cs"), "line\n".repeat(10)).unwrap();
    let tree: Explorer = Explorer::open(&root).unwrap();
    let start: PathBuf = root.clone();
    let (view, vcx): (Entity<ExplorerView>, &mut VisualTestContext) =
        cx.add_window_view(|_: &mut Window, cx: &mut gpui::Context<ExplorerView>| {
            crate::launch::fresh_view(tree, (start, false), WindowAppearance::Dark, cx)
        });
    vcx.run_until_parked();
    click(vcx, "open-tests");
    let stack: String = format!(
        "   at T.S.Fails() in {a}:line 1\n   at System.Runtime.Run()\n   at T.S.Helper() in {b}:line 7\n   at T.S.Mapped() in /_/B.cs:line 2\n   at T.S.Gone() in /nowhere/C.cs:line 3",
        a = root.join("A.cs").display(),
        b = root.join("B.cs").display(),
    );
    view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            state.tests.detail = Some(bb_testkit::SpecResult {
                fqn: bb_testkit::Fqn::new("T.S.Fails").unwrap(),
                outcome: Outcome::Failed,
                duration: std::time::Duration::ZERO,
                message: Some(String::from("Expected 3 but was 2")),
                stack: Some(stack),
            });
            cx.notify();
        },
    );
    vcx.run_until_parked();
    (dir, root, view, vcx)
}

#[gpui::test]
fn a_never_built_project_is_built_on_expand_unless_no_write(cx: &mut TestAppContext) {
    for no_write in [true, false] {
        let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
        let root: PathBuf = dir.path().canonicalize().unwrap();
        let project: PathBuf = write_fixture(&root);
        let tree: Explorer = Explorer::open(&root).unwrap();
        let (view, vcx): (Entity<ExplorerView>, &mut VisualTestContext) =
            cx.add_window_view(|_: &mut Window, cx: &mut gpui::Context<ExplorerView>| {
                crate::launch::fresh_view(
                    tree,
                    (root.clone(), no_write),
                    WindowAppearance::Dark,
                    cx,
                )
            });
        vcx.run_until_parked();
        click(vcx, "open-tests");
        vcx.run_until_parked();
        click(vcx, "test-project");
        wait_for(&view, vcx, settled(&project));
        let (specs, error): (usize, Option<String>) =
            view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
                let tests: &crate::tests_panel::model::ProjectTests =
                    state.tests.model.projects().get(&project).unwrap();
                (tests.specs.len(), tests.error.clone())
            });
        if no_write {
            assert!(
                error
                    .as_deref()
                    .is_some_and(|text: &str| text.contains("--no-write")),
                "{error:?}"
            );
            assert!(!root.join("bin").exists(), "--no-write builds nothing");
        } else {
            assert_eq!(error, None);
            assert!(specs >= 2, "{specs} specs listed after the build");
            assert!(root.join("bin").exists(), "the project was built");
        }
    }
}

mod bb_output;
mod finding;
mod pane;
mod shown;
