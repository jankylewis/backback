//! Folding the Tests tree: BB-BUG-024 (heads fold and open) and BB-FEAT-083
//! (it starts folded below the project, as Rider).

use std::path::Path;

use bb_testkit::Fqn;
use gpui::TestAppContext;

use super::{click, shown, tree_window, Rig, NAMES};
use crate::ExplorerView;

/// BB-FEAT-083, as Rider: a project opens on its namespaces, folded; opening
/// one shows its classes folded; opening a class shows its tests.
#[gpui::test]
fn opening_a_level_shows_the_next_level_folded(cx: &mut TestAppContext) {
    let (_dir, _project, view, vcx): Rig<'_> = tree_window(cx);
    view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            state.tests.opened.clear();
            cx.notify();
        },
    );
    vcx.run_until_parked();
    assert!(shown(vcx, "test-ns-Sample.Auth"));
    assert!(
        !shown(vcx, "test-class-Sample.Auth.OutcomeSpec"),
        "namespace folded"
    );
    click(vcx, "test-ns-Sample.Auth");
    assert!(shown(vcx, "test-class-Sample.Auth.OutcomeSpec"));
    assert!(
        !shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes"),
        "class folded"
    );
    click(vcx, "test-class-Sample.Auth.OutcomeSpec");
    assert!(shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes"));
    assert!(shown(vcx, "test-method-Sample.Auth.OutcomeSpec.Counts"));
    assert!(
        !shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Counts(1)"),
        "a parameterised method folded"
    );
    view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            state.tests.opened.clear();
            state.tests.filter = String::from("Counts(2)").into();
            cx.notify();
        },
    );
    vcx.run_until_parked();
    assert!(
        shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Counts(2)"),
        "a typed filter shows its matches inside folded groups"
    );
}

/// Open every group, as a user would (BB-FEAT-083: they start folded).
pub(super) fn open_all(state: &mut ExplorerView, project: &Path) {
    use crate::tests_panel::Group;
    for name in NAMES {
        let fqn: Fqn = Fqn::new(name).unwrap();
        let parts: bb_testkit::FqnParts<'_> = fqn.parts();
        let owner: String = format!("{}.{}", parts.namespace, parts.class);
        for group in [
            Group::Namespace(parts.namespace.to_owned()),
            Group::Class(owner),
            Group::Method(fqn.method().to_owned()),
        ] {
            state.tests.opened.insert((project.to_path_buf(), group));
        }
    }
}

#[gpui::test]
fn namespace_class_and_method_heads_fold_and_open(cx: &mut TestAppContext) {
    let (_dir, _project, _view, vcx): Rig<'_> = tree_window(cx);
    assert!(shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes"));
    click(vcx, "test-class-Sample.Auth.OutcomeSpec");
    assert!(
        !shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes"),
        "class folded"
    );
    assert!(!shown(vcx, "test-method-Sample.Auth.OutcomeSpec.Counts"));
    assert!(shown(vcx, "test-ns-Sample.Auth"));
    click(vcx, "test-class-Sample.Auth.OutcomeSpec");
    assert!(
        shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes"),
        "class open"
    );
    click(vcx, "test-ns-Sample.Auth");
    assert!(
        !shown(vcx, "test-class-Sample.Auth.OutcomeSpec"),
        "namespace folded"
    );
    assert!(!shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Fails"));
    click(vcx, "test-ns-Sample.Auth");
    assert!(
        shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Fails"),
        "namespace open"
    );
    click(vcx, "test-method-Sample.Auth.OutcomeSpec.Counts");
    assert!(
        !shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Counts(1)"),
        "method folded"
    );
    assert!(shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes"));
}

/// BB-BUG-099: a project lists its tests on first open, so a row that was
/// never listed shows no counts; `(0 / 0 / 0 / 0)` read as "no tests found".
#[test]
fn a_project_that_was_never_listed_shows_no_counts() {
    use crate::tests_panel::model::TestModel;

    let path: &Path = Path::new("/w/Tests.csproj");
    let mut model: TestModel = TestModel::default();
    model.add_project(path.to_path_buf());
    let unlisted: String =
        super::super::project_label("▸", "Tests", &model.projects()[path], model.counts(path));
    assert_eq!(unlisted, "▸ Tests");
    model.merge(path, super::listing(&NAMES));
    let listed: String =
        super::super::project_label("▸", "Tests", &model.projects()[path], model.counts(path));
    assert_eq!(listed, "▸ Tests (0 / 0 / 0 / 4)");
}

/// BB-FEAT-124 (headmate 2026-12-18): a Build shows it is building, in its
/// row and the status bar; a list after it says what it found, and a failed
/// build opens the Output box with the build's output.
#[gpui::test]
fn a_build_shows_its_progress_then_how_it_ended(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): Rig<'_> = tree_window(cx);
    let (building, at): (&'static str, std::path::PathBuf) =
        ("test-building-Tests", project.clone());
    vcx.update(|window: &mut gpui::Window, cx: &mut gpui::App| {
        view.update(
            cx,
            |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
                crate::tests_panel::build_begin(v, &at, window, cx);
            },
        );
    });
    vcx.run_until_parked();
    assert!(
        vcx.debug_bounds(building).is_some(),
        "the row says it builds"
    );
    assert!(
        said(&view, vcx).starts_with("Building Tests"),
        "{}",
        said(&view, vcx)
    );
    view.update(
        vcx,
        |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            crate::tests_panel::build_end(v, &project, &Ok(super::listing(&NAMES)));
            cx.notify();
        },
    );
    vcx.run_until_parked();
    assert!(vcx.debug_bounds(building).is_none(), "done");
    assert!(
        said(&view, vcx).contains("tests listed"),
        "{}",
        said(&view, vcx)
    );
}

fn said(view: &gpui::Entity<ExplorerView>, vcx: &mut gpui::VisualTestContext) -> String {
    view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        v.status.clone().unwrap_or_default()
    })
}

/// BB-FEAT-124: a failed build opens the Output box with the build's output.
#[gpui::test]
fn a_failed_build_opens_the_output(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): Rig<'_> = tree_window(cx);
    let failed: String = String::from("dotnet build failed: the compiler stopped");
    let again: std::path::PathBuf = project.clone();
    vcx.update(|window: &mut gpui::Window, cx: &mut gpui::App| {
        view.update(
            cx,
            |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
                crate::tests_panel::build_begin(v, &again, window, cx);
                crate::tests_panel::build_end(v, &again, &Err(failed.clone()));
            },
        );
    });
    let (open, out): (bool, String) = view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        (v.tests.output_open, v.tests.output.clone())
    });
    assert!(open && out == failed, "the Output box shows the build");
    assert!(said(&view, vcx).contains("failed"), "{}", said(&view, vcx));
}
