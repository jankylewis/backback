//! BB-FEAT-129 through the window: a pane dragged by its title.

use bb_ui::{Strips, Typography};
use gpui::{Bounds, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext};

use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig};
use crate::ExplorerView;

/// The rig with the terminal, Problems and an output showing.
fn all_shown(cx: &mut TestAppContext) -> (Rig, &mut VisualTestContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = rig_with(cx, false, true, "class A {}\n");
    vcx.simulate_resize(gpui::size(gpui::px(1600.0), gpui::px(1200.0)));
    vcx.dispatch_action(crate::terminal::ToggleTerminal);
    change(&rig, vcx, |v: &mut ExplorerView| {
        v.intel.problems_open = true;
        v.tests.message = Some("word ".repeat(200));
    });
    (rig, vcx)
}

fn change(rig: &Rig, vcx: &mut VisualTestContext, change: impl FnOnce(&mut ExplorerView)) {
    rig.view.update(
        vcx,
        |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            change(v);
            cx.notify();
        },
    );
    vcx.run_until_parked();
}

fn fonts(vcx: &mut VisualTestContext, change: impl FnOnce(&mut Typography)) {
    vcx.update(|_: &mut gpui::Window, cx: &mut gpui::App| {
        let mut fonts: Typography = crate::settings::typography(cx);
        change(&mut fonts);
        crate::settings::apply(cx, fonts);
    });
    vcx.run_until_parked();
}

fn at(vcx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    vcx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("no {selector}"))
}

/// Drag the title `grip` onto the middle of `target`, a frame per step.
fn drop_on(vcx: &mut VisualTestContext, grip: &'static str, target: &'static str) {
    let from: Point<Pixels> = at(vcx, grip).center();
    let held: Option<MouseButton> = Some(MouseButton::Left);
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    let near: Point<Pixels> = from + gpui::point(gpui::px(5.0), gpui::px(0.0));
    vcx.simulate_mouse_move(near, held, Modifiers::default());
    let to: Point<Pixels> = at(vcx, target).center();
    vcx.simulate_mouse_move(to, held, Modifiers::default());
    let name: Point<Pixels> = at(vcx, "drag-ghost").origin;
    assert!(
        (name - to).magnitude() < 9.0,
        "{name:?} at the pointer {to:?}"
    );
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    assert!(vcx.debug_bounds("drag-ghost").is_none(), "it is let go");
}

fn panes(vcx: &mut VisualTestContext) -> Strips {
    vcx.update(|_: &mut gpui::Window, cx: &mut gpui::App| crate::settings::typography(cx).strips)
}

/// The panes lie side by side in this order, equally high and wide.
fn side_by_side(vcx: &mut VisualTestContext, names: &[&'static str]) -> f32 {
    let all: Vec<Bounds<Pixels>> = names.iter().map(|n: &&'static str| at(vcx, n)).collect();
    for pair in all.windows(2) {
        assert_eq!(pair[1].left() - pair[0].right(), gpui::px(4.0), "{names:?}");
        assert_eq!(
            (pair[0].top(), pair[0].bottom()),
            (pair[1].top(), pair[1].bottom())
        );
        let apart: f32 = f32::from(pair[0].size.width - pair[1].size.width);
        assert!(apart.abs() <= 2.0, "{names:?}: {all:?}");
    }
    f32::from(all[all.len() - 1].right() - all[0].left())
}

/// The columns the shell itself says it has, asked with a new `mark`.
fn shell_columns(rig: &Rig, vcx: &mut VisualTestContext, mark: &str) -> f32 {
    rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        let line: String = format!("echo {mark}$(tput cols)_\r");
        v.terminal.session().unwrap().input(line.into_bytes());
    });
    for _ in 0..500 {
        vcx.run_until_parked();
        let told: Option<u16> = rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
            let rows: Vec<String> = v.terminal.session().unwrap().screen().rows;
            rows.iter()
                .find_map(|row: &String| row.strip_prefix(mark)?.strip_suffix('_')?.parse().ok())
        });
        if let Some(told) = told {
            return f32::from(told);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("the shell did not answer");
}

#[gpui::test]
fn the_terminal_dropped_on_the_output_splits_the_bottom_in_two(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = all_shown(cx);
    let strip: Bounds<Pixels> = at(vcx, "strip-pane-output");
    let whole: f32 = f32::from(at(vcx, "strip-pane-terminal").size.width);
    let columns: f32 = shell_columns(&rig, vcx, "all_");
    drop_on(vcx, "grip-terminal", "strip-drop-output-left");
    let wide: f32 = side_by_side(vcx, &["strip-pane-terminal", "strip-pane-output"]);
    assert_eq!(wide, 1600.0);
    let after: Bounds<Pixels> = at(vcx, "strip-pane-output");
    assert_eq!((after.top(), after.bottom()), (strip.top(), strip.bottom()));
    let half: f32 = f32::from(at(vcx, "strip-pane-terminal").size.width);
    let kept: f32 = shell_columns(&rig, vcx, "half_") / columns;
    assert!((kept - half / whole).abs() < 0.02, "the shell fits: {kept}");
    // The other half, and there and back within the strip.
    drop_on(vcx, "grip-terminal", "strip-drop-output-right");
    side_by_side(vcx, &["strip-pane-output", "strip-pane-terminal"]);
}

#[gpui::test]
fn three_panes_fit_and_a_fourth_is_refused(cx: &mut TestAppContext) {
    let (_rig, vcx): (Rig, &mut VisualTestContext) = all_shown(cx);
    drop_on(vcx, "grip-terminal", "strip-drop-output-left");
    drop_on(vcx, "grip-results", "strip-drop-output-right");
    let three: [&str; 3] = [
        "strip-pane-terminal",
        "strip-pane-output",
        "strip-pane-results",
    ];
    assert_eq!(side_by_side(vcx, &three), 1600.0);
    let full: Strips = panes(vcx);
    drop_on(vcx, "grip-explorer", "strip-drop-output-left");
    assert_eq!(panes(vcx), full, "a fourth is refused");
}

#[gpui::test]
fn the_explorer_and_tests_drop_into_the_bottom_and_go_back(cx: &mut TestAppContext) {
    let (_rig, vcx): (Rig, &mut VisualTestContext) = all_shown(cx);
    let before: Bounds<Pixels> = at(vcx, "explorer-panel");
    drop_on(vcx, "grip-explorer", "strip-drop-output-right");
    side_by_side(vcx, &["strip-pane-output", "strip-pane-explorer"]);
    assert_eq!(at(vcx, "pane-0").size.width, gpui::px(1600.0), "editor");
    assert!(vcx.debug_bounds("explorer-resize-edge").is_none());
    let tests: Point<Pixels> = at(vcx, "open-tests").center();
    vcx.simulate_click(tests, Modifiers::default());
    assert_eq!(at(vcx, "tests-panel"), at(vcx, "strip-pane-explorer"));
    let files: Point<Pixels> = at(vcx, "open-files").center();
    vcx.simulate_click(files, Modifiers::default());
    drop_on(vcx, "grip-explorer", "strip-drop-editor");
    assert_eq!(panes(vcx), Strips::default());
    assert_eq!(at(vcx, "explorer-panel"), before);
}

#[gpui::test]
fn over_the_editor_a_pane_gets_its_own_strip_back(cx: &mut TestAppContext) {
    let (_rig, vcx): (Rig, &mut VisualTestContext) = all_shown(cx);
    let names: [&str; 3] = [
        "strip-pane-results",
        "strip-pane-terminal",
        "strip-pane-output",
    ];
    let before: Vec<Bounds<Pixels>> = names.iter().map(|n: &&'static str| at(vcx, n)).collect();
    drop_on(vcx, "grip-output", "strip-drop-terminal-right");
    let wide: f32 = side_by_side(vcx, &["strip-pane-terminal", "strip-pane-output"]);
    assert_eq!(wide, f32::from(before[1].size.width), "under the editor");
    drop_on(vcx, "grip-output", "strip-drop-editor");
    let after: Vec<Bounds<Pixels>> = names.iter().map(|n: &&'static str| at(vcx, n)).collect();
    assert_eq!(after, before);
    drop_on(vcx, "grip-terminal", "strip-drop-editor");
    drop_on(vcx, "grip-terminal", "explorer-panel");
    drop_on(vcx, "grip-terminal", "strip-drop-terminal-left");
    assert_eq!(panes(vcx), Strips::default());
}

#[gpui::test]
fn the_line_between_panes_drags_and_a_hidden_pane_gives_its_room(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = all_shown(cx);
    drop_on(vcx, "grip-terminal", "strip-drop-output-left");
    let was: Pixels = at(vcx, "strip-pane-terminal").size.width;
    let by: Point<Pixels> = gpui::point(gpui::px(120.0), gpui::px(0.0));
    crate::editor::pane_tests::drag(vcx, "strip-line-terminal", by);
    let now: Pixels = at(vcx, "strip-pane-terminal").size.width;
    assert!(
        (f32::from(now - was) - 120.0).abs() <= 1.0,
        "{was} -> {now}"
    );
    fonts(vcx, |t: &mut Typography| t.wrap = true);
    let rows: fn(&mut ExplorerView, &mut gpui::Context<ExplorerView>) -> usize =
        |v: &mut ExplorerView, _: &mut gpui::Context<ExplorerView>| v.tests.pane.row_count();
    let narrow: usize = rig.view.update(vcx, rows);
    change(&rig, vcx, |v: &mut ExplorerView| v.terminal.open = false);
    assert_eq!(at(vcx, "strip-pane-output").size.width, gpui::px(1600.0));
    assert!(
        rig.view.update(vcx, rows) < narrow,
        "the text wraps to the pane"
    );
    change(&rig, vcx, |v: &mut ExplorerView| v.terminal.open = true);
    assert_eq!(at(vcx, "strip-pane-terminal").size.width, now, "its place");
}

/// At a large font the title row is higher than 22 px: the terminal counted
/// one row too many and its last line was cut off (BB-BUG-111).
#[gpui::test]
fn the_last_line_of_the_terminal_is_in_sight_at_every_size(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = all_shown(cx);
    for size in [13.0, 18.0, 22.0, 32.0] {
        fonts(vcx, |t: &mut Typography| t.base = size);
        for high in [200.0, 215.0, 230.0, 245.0, 260.0, 275.0, 290.0, 305.0] {
            change(&rig, vcx, |v: &mut ExplorerView| v.lines.terminal_px = high);
            let (grid, pane): (Bounds<Pixels>, Bounds<Pixels>) =
                (at(vcx, "terminal-grid"), at(vcx, "strip-pane-terminal"));
            assert!(
                grid.bottom() <= pane.bottom(),
                "{size} pt, {high}: {grid:?} {pane:?}"
            );
        }
    }
}

/// A third of the window at 22 pt is narrow for the Debug title: its ✕ and
/// buttons stay, the words give way.
#[gpui::test]
fn the_cross_of_every_pane_stays_in_sight_in_a_third(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = all_shown(cx);
    fonts(vcx, |t: &mut Typography| t.base = 22.0);
    drop_on(vcx, "grip-terminal", "strip-drop-output-left");
    drop_on(vcx, "grip-results", "strip-drop-output-right");
    change(&rig, vcx, |v: &mut ExplorerView| {
        drop(crate::run::bb_debug::session::control::fake_paused(
            v,
            Vec::new(),
            None,
        ));
    });
    for (cross, pane) in [
        ("terminal-close", "strip-pane-terminal"),
        ("output-hide", "strip-pane-output"),
        ("debug-step-out", "strip-pane-results"),
        ("debug-panel-close", "strip-pane-results"),
    ] {
        let (cross_at, pane_at): (Bounds<Pixels>, Bounds<Pixels>) = (at(vcx, cross), at(vcx, pane));
        assert!(
            cross_at.right() <= pane_at.right(),
            "{cross}: {cross_at:?} in {pane_at:?}"
        );
    }
}
