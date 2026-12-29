//! BB-FEAT-128: the output pane spans the window under the editor and the
//! tool window; Settings turns it and each explorer on or off.

use bb_ui::{Shown, Typography};
use gpui::{Bounds, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, Window};

use super::failure_window;
use super::pane::{bounds, place, set, Rig};
use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig as CodeRig};
use crate::ExplorerView;

/// The pane lies across the whole window, under the editor and the tool
/// window, on the EXPLORER side as well.
#[gpui::test]
fn the_pane_spans_the_window_under_both_sides(cx: &mut TestAppContext) {
    let (_dir, _root, _view, vcx): Rig<'_> = failure_window(cx);
    let window: gpui::Size<Pixels> =
        vcx.update(|window: &mut Window, _: &mut gpui::App| window.viewport_size());
    for side in ["tests-panel", "explorer-panel"] {
        let pane: Bounds<Pixels> = bounds(vcx, "output-pane");
        assert_eq!(pane.size.width, window.width, "{side}");
        assert!(bounds(vcx, side).bottom() <= pane.top(), "{side}");
        assert!(bounds(vcx, "pane-0").bottom() <= pane.top(), "{side}");
        super::click(vcx, "open-files");
    }
}

fn shows(vcx: &mut VisualTestContext, name: &'static str) -> bool {
    vcx.debug_bounds(name).is_some()
}

#[gpui::test]
fn settings_turn_the_pane_off_and_output_brings_it_back(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    let pane: Point<Pixels> = place(&view, vcx, (2, 4));
    vcx.simulate_click(pane, Modifiers::default());
    super::click(vcx, "output-hide");
    assert!(!shows(vcx, "output-pane"));
    let editor_has_keys: bool = vcx.update(|window: &mut Window, cx: &mut gpui::App| {
        !crate::settings::typography(cx).shown.output
            && view.read(cx).editor_focus.is_focused(window)
    });
    assert!(editor_has_keys, "the keys do not stay with a hidden pane");
    vcx.update(|_: &mut Window, cx: &mut gpui::App| {
        view.update(
            cx,
            |v: &mut ExplorerView, _: &mut gpui::Context<ExplorerView>| {
                v.tests.output = "the run".to_owned();
            },
        );
    });
    super::click(vcx, "toolbar-Output");
    assert!(shows(vcx, "output-pane"));
    assert!(view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| v.tests.output_open));
}

/// With the pane off, or a run that printed nothing, a message of TESTS
/// still shows: in the status bar, or in the pane.
#[gpui::test]
fn a_tests_message_is_never_lost(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    let why: &str = "dotnet was not found";
    view.update(
        vcx,
        |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            v.tests.detail = None;
            v.tests.output_open = true;
            v.tests.message = Some(why.to_owned());
            assert_eq!(crate::editor::said(v, false), Some(why), "pane off");
            assert_eq!(crate::editor::said(v, true), None, "the pane says it");
            v.status = Some("Saved".to_owned());
            assert_eq!(crate::editor::said(v, false), Some("Saved"));
            cx.notify();
        },
    );
    vcx.run_until_parked();
    assert!(shows(vcx, "output-pane"));
    let drawn: String = view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        let first: crate::editor::wrap::Row = v.tests.pane.row(0).unwrap();
        v.tests.pane.row_text(&first)
    });
    assert_eq!(drawn, why, "the run printed nothing: the message shows");
}

/// The code explorer off from the start: TESTS takes its place and finds
/// the projects, though nobody clicked its tab.
#[gpui::test]
fn tests_in_the_explorers_place_finds_its_projects(cx: &mut TestAppContext) {
    let (rig, vcx): (CodeRig, &mut VisualTestContext) = rig_with(cx, false, true, "class A {}\n");
    std::fs::write(
        rig.root.join("Specs.csproj"),
        "<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup>\
         <PackageReference Include=\"NUnit\" Version=\"4.6.1\" />\
         <PackageReference Include=\"Microsoft.NET.Test.Sdk\" Version=\"17.14.1\" />\
         </ItemGroup></Project>",
    )
    .unwrap();
    assert!(!shows(vcx, "tests-panel"));
    set(vcx, |t: &mut Typography| t.shown.explorer = false);
    super::wait_for(&rig.view, vcx, |v: &ExplorerView| {
        v.tests.scan == crate::tests_panel::Scan::Done
    });
    let projects: usize = rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        v.tests.model.projects().len()
    });
    assert_eq!(projects, 1);
}

/// Each explorer turned off has no tab and gives way to the other; both
/// off leave the editor the whole width, and the window's keys still work.
#[gpui::test]
fn each_explorer_turns_off_and_the_editor_takes_the_room(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    set(vcx, |t: &mut Typography| t.shown.tests = false);
    assert!(shows(vcx, "explorer-panel") && !shows(vcx, "tests-panel"));
    assert!(shows(vcx, "open-files") && !shows(vcx, "open-tests"));
    set(vcx, |t: &mut Typography| {
        t.shown = Shown {
            explorer: false,
            ..Shown::default()
        };
    });
    assert!(shows(vcx, "tests-panel") && !shows(vcx, "explorer-panel"));
    assert!(shows(vcx, "open-tests") && !shows(vcx, "open-files"));
    set(vcx, |t: &mut Typography| t.shown.tests = false);
    assert!(!shows(vcx, "tests-panel") && !shows(vcx, "explorer-panel"));
    assert!(!shows(vcx, "explorer-resize-edge"), "nothing to drag");
    let window: gpui::Size<Pixels> =
        vcx.update(|window: &mut Window, _: &mut gpui::App| window.viewport_size());
    assert_eq!(bounds(vcx, "pane-0").size.width, window.width);
    vcx.update(|window: &mut Window, cx: &mut gpui::App| {
        let focus: gpui::FocusHandle = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    vcx.run_until_parked();
    vcx.dispatch_action(crate::theme::ToggleTheme);
    let toggled: bool = vcx.update(|_: &mut Window, cx: &mut gpui::App| {
        crate::settings::typography(cx).theme.is_some()
    });
    assert!(toggled, "a window key works with the tool window's focus");
}

/// Clicks, wrapping and scrolling measure the editor by this width.
#[gpui::test]
fn with_no_explorer_the_editor_measures_the_whole_window(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    let window: gpui::Size<Pixels> =
        vcx.update(|window: &mut Window, _: &mut gpui::App| window.viewport_size());
    for right in [false, true] {
        for none in [false, true] {
            set(vcx, |t: &mut Typography| {
                t.panel_right = right;
                (t.shown.explorer, t.shown.tests) = (!none, !none);
            });
            let (editor, panel): (f32, f32) =
                view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
                    (v.lines.widths.iter().sum(), v.panel_width + 6.0)
                });
            let beside: f32 = if none { 0.0 } else { panel };
            assert_eq!(editor + beside, f32::from(window.width), "{right} {none}");
        }
    }
}
