use gpui::{Modifiers, TestAppContext};

use super::{click, filter_text, tree_window, Rig};
use crate::ExplorerView;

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
            state.tests.filter = "RegresionLongFilterName".repeat(10);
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
