use gpui::{Modifiers, TestAppContext};

use super::{click, filter_text, shown, tree_window, Rig};
use crate::ExplorerView;

/// The fixture's spec file as an Apex project writes it (every NMC spec):
/// `[ApexTest]`, its ADO case id in `[AdoCase]` and the display name.
pub(super) const APEX_SPEC: &str = "using ApexTest;\nnamespace Sample.Auth;\npublic class OutcomeSpec\n{\n    [ApexTest(DisplayName = \"[TC 60574] Smk passes\")]\n    [AdoCase(60574)]\n    public async Task Passes()\n    {\n        await Task.Yield();\n    }\n    [ApexTest(DisplayName = \"[TC 60575] Smk fails\")]\n    [AdoCase(60575)]\n    public async Task Fails()\n    {\n        await Task.Yield();\n    }\n}\n";

/// BB-BUG-101: a test's ADO case id pasted in the filter shows that test; the
/// id is in its attributes, never in its full name.
#[gpui::test]
fn a_pasted_case_id_shows_the_test_that_carries_it(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): Rig<'_> = tree_window(cx);
    std::fs::write(project.parent().unwrap().join("OutcomeSpec.cs"), APEX_SPEC).unwrap();
    click(vcx, "test-filter");
    vcx.write_to_clipboard(gpui::ClipboardItem::new_string("60575".to_owned()));
    vcx.simulate_keystrokes("cmd-v");
    for _ in 0..500 {
        vcx.run_until_parked();
        let done: bool = view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
            crate::tests_panel::find::hint(state).is_none()
        });
        if done {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(
        shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Fails"),
        "TC 60575"
    );
    assert!(!shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes"));
    assert!(!shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Counts(1)"));
    vcx.simulate_keystrokes("backspace");
    vcx.run_until_parked();
    assert!(
        !shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Fails"),
        "a typed, unsearched 6057 names no test by its head"
    );
}

#[gpui::test]
fn a_long_right_docked_tests_filter_keeps_the_edit_visible(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): Rig<'_> = tree_window(cx);
    std::fs::write(
        project.parent().unwrap().join("OutcomeSpec.cs"),
        format!("{}// {}\n", super::SPEC, "word ".repeat(250)),
    )
    .unwrap();
    click(vcx, "test-spec-Sample.Auth.OutcomeSpec.Passes");
    vcx.run_until_parked();
    view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        assert!(state.tabs.active_tab().is_some());
    });
    vcx.update(|_: &mut gpui::Window, cx: &mut gpui::App| {
        let mut fonts: bb_ui::Typography = crate::settings::typography(cx);
        fonts.panel_right = true;
        crate::settings::apply(cx, fonts);
    });
    view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            state.status = Some("C# server failed: ".repeat(30));
            state.tests.filter = "RegresionLongFilterName".repeat(10).into();
            cx.notify();
        },
    );
    vcx.run_until_parked();
    let row: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("test-filter").unwrap();
    let panel: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("tests-panel").unwrap();
    let text: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("test-filter-text").unwrap();
    assert!(
        text.right() <= panel.right(),
        "text {text:?} within {panel:?}"
    );
    let target: gpui::Point<gpui::Pixels> =
        gpui::point(row.left() + gpui::px(30.0), row.center().y);
    vcx.simulate_click(target, Modifiers::default());
    vcx.simulate_keystrokes("d");
    vcx.run_until_parked();
    assert!(filter_text(&view, vcx).ends_with('d'));
    let viewport: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("test-filter-text").unwrap();
    let caret: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("test-filter-caret").unwrap();
    assert!(
        caret.left() >= viewport.left(),
        "caret {caret:?} within {viewport:?}"
    );
    assert!(
        caret.right() <= viewport.right(),
        "caret {caret:?} within {viewport:?}"
    );
}

/// BB-BUG-104: a typed case id, with a project still unlisted, kept its text
/// hidden behind the search hint, and the open project showed no row at all.
/// The text keeps its room, a search icon searches as Enter does, and an open
/// project with no match says so.
#[gpui::test]
fn a_typed_case_id_stays_visible_and_the_search_icon_finds_it(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): Rig<'_> = tree_window(cx);
    let root: std::path::PathBuf = project.parent().unwrap().to_path_buf();
    std::fs::write(root.join("OutcomeSpec.cs"), APEX_SPEC).unwrap();
    std::fs::create_dir(root.join("other")).unwrap();
    let other: std::path::PathBuf = root.join("other").join("Other.csproj");
    view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            state.tests.model.add_project(other.clone());
            cx.notify();
        },
    );
    click(vcx, "test-filter");
    vcx.simulate_keystrokes("6 0 5 7 5");
    vcx.run_until_parked();
    assert!(shown(vcx, "test-filter-hint"), "Enter would search");
    let text: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("test-filter-text").unwrap();
    assert!(
        text.size.width >= gpui::px(40.0),
        "the typed 60575 keeps its room: {text:?}"
    );
    assert!(shown(vcx, "test-filter-search"), "a search icon");
    assert!(shown(vcx, "test-project-nomatch-Tests"), "no match, said");
    assert!(!shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Fails"));
    click(vcx, "test-filter-search");
    for _ in 0..500 {
        vcx.run_until_parked();
        let done: bool = view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
            crate::tests_panel::find::hint(state).is_none()
        });
        if done {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(
        shown(vcx, "test-spec-Sample.Auth.OutcomeSpec.Fails"),
        "the icon searched the sources: TC 60575"
    );
    assert!(!shown(vcx, "test-project-nomatch-Tests"));
}

/// BB-BUG-105: a spec added after the last build (a branch switch) is in the
/// sources but not in the rows. The search says so instead of "no test
/// source holds", and the project row is marked out of date with a Build.
#[gpui::test]
fn a_test_missing_from_the_last_build_is_named_and_offers_a_build(cx: &mut TestAppContext) {
    let (_dir, project, view, vcx): Rig<'_> = tree_window(cx);
    let root: std::path::PathBuf = project.parent().unwrap().to_path_buf();
    let added: String = APEX_SPEC
        .replace("Fails()", "Added()")
        .replace("60575", "70001");
    std::fs::write(root.join("OutcomeSpec.cs"), added).unwrap();
    list_from_an_old_build(&view, vcx, &project);
    click(vcx, "test-filter");
    vcx.simulate_keystrokes("7 0 0 0 1 enter");
    for _ in 0..500 {
        vcx.run_until_parked();
        let done: bool = view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
            !state.tests.search.finding() && state.tests.model.projects()[&project].stale
        });
        if done {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let said: String = view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        state.tests.message.clone().unwrap_or_default()
    });
    assert!(said.contains("OutcomeSpec.Added"), "names the test: {said}");
    assert!(said.contains("last build"), "says why: {said}");
    assert!(shown(vcx, "test-project-nomatch-Tests"));
    assert!(shown(vcx, "test-build-Tests"), "out of date: Build");
    view.update(
        vcx,
        |state: &mut ExplorerView, _: &mut gpui::Context<ExplorerView>| {
            state.tabs.set_no_write();
        },
    );
    click(vcx, "test-build-Tests");
    let refused: String = view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        state.tests.message.clone().unwrap_or_default()
    });
    assert!(refused.starts_with("Build refused"), "{refused}");
}

/// List `project` from a `Tests.dll` written an hour ago.
fn list_from_an_old_build(
    view: &gpui::Entity<ExplorerView>,
    vcx: &mut gpui::VisualTestContext,
    project: &std::path::Path,
) {
    let dll: std::path::PathBuf = project.parent().unwrap().join("Tests.dll");
    std::fs::write(&dll, "").unwrap();
    let old: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(&dll)
        .unwrap()
        .set_modified(old)
        .unwrap();
    view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            let mut list: bb_testkit::SpecList = super::listing(&super::NAMES);
            list.assembly = dll.clone();
            state.tests.model.merge(project, list);
            cx.notify();
        },
    );
}
