//! BB-BUG-102: the output box was 120 points high, cut long lines and could
//! not move. It is a third of the window until its top edge is dragged
//! (BB-FEAT-128), it scrolls sideways, and
//! Open in tab shows the whole text in a read-only tab.

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use std::path::PathBuf;

use super::{at, failure_window, wait_for};
use crate::ExplorerView;

type Window<'a> = (
    tempfile::TempDir,
    std::path::PathBuf,
    Entity<ExplorerView>,
    &'a mut VisualTestContext,
);

/// A failure whose message is far wider than the panel.
fn wide_failure(cx: &mut TestAppContext) -> Window<'_> {
    let (dir, root, view, vcx): Window<'_> = failure_window(cx);
    view.update(
        vcx,
        |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            if let Some(result) = state.tests.detail.as_mut() {
                result.message = Some(format!("Apex operation timed out {}", "x".repeat(400)));
            }
            cx.notify();
        },
    );
    vcx.run_until_parked();
    (dir, root, view, vcx)
}

fn resize(vcx: &mut VisualTestContext, height: f32) {
    vcx.simulate_resize(gpui::size(gpui::px(1520.0), gpui::px(height)));
    vcx.run_until_parked();
}

fn detail_height(vcx: &mut VisualTestContext) -> f32 {
    f32::from(vcx.debug_bounds("test-detail").unwrap().size.height)
}

#[gpui::test]
fn the_output_box_drags_taller_and_scrolls_sideways(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Window<'_> = wide_failure(cx);
    for height in [700.0, 1002.0] {
        resize(vcx, height);
        let text: f32 = detail_height(vcx);
        assert!((text - height / 3.0).abs() <= 1.0, "{text} of {height}");
    }
    let tall: f32 = detail_height(vcx);
    crate::editor::pane_tests::drag(
        vcx,
        "test-detail-edge",
        gpui::point(gpui::px(0.0), gpui::px(-100.0)),
    );
    let taller: f32 = detail_height(vcx);
    assert!(
        (taller - tall - 100.0).abs() <= 1.0,
        "box {tall} -> {taller}"
    );
    resize(vcx, 900.0);
    let kept: f32 = detail_height(vcx);
    assert!(
        (kept - taller).abs() <= 1.0,
        "a dragged height stays: {kept}"
    );
    let wide: f32 = view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
        f32::from(
            state
                .tests
                .pane
                .scroll
                .0
                .borrow()
                .base_handle
                .max_offset()
                .x,
        )
    });
    assert!(wide > 100.0, "a long line scrolls sideways: {wide}");
}

#[gpui::test]
fn open_in_tab_shows_the_whole_output_read_only(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Window<'_> = wide_failure(cx);
    let bounds: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("test-detail-open-tab").unwrap();
    vcx.simulate_click(bounds.center(), gpui::Modifiers::default());
    vcx.run_until_parked();
    let (name, text, read_only, dirty): (String, String, bool, bool) =
        view.read_with(vcx, |state: &ExplorerView, _: &gpui::App| {
            let tab: &crate::editor::Tab = state.tabs.active_tab().unwrap();
            (
                tab.path.file_name().unwrap().to_string_lossy().into_owned(),
                tab.document.text(),
                tab.read_only,
                tab.document.is_dirty(),
            )
        });
    assert_eq!(name, "Fails output");
    assert!(text.contains(&"x".repeat(400)), "the whole message");
    assert!(text.contains("at T.S.Helper()"), "the stack");
    assert!(
        read_only && !dirty,
        "read-only, and closing it asks nothing"
    );
}

/// Click a line's start: a line keeps its full width and scrolls sideways
/// (BB-BUG-102), so its centre may be past the box's right edge.
pub(super) fn click_start(vcx: &mut VisualTestContext, selector: &'static str) {
    let bounds: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds(selector).unwrap();
    let at: gpui::Point<gpui::Pixels> =
        gpui::point(bounds.left() + gpui::px(20.0), bounds.center().y);
    vcx.simulate_click(at, Modifiers::default());
    vcx.run_until_parked();
}

/// BBEOD18: every stack frame with a source is a link to its call site;
/// framework frames are plain; `/_/` (deterministic build) paths map to the
/// opened root; a file not on this machine is said in the status bar.
#[gpui::test]
fn each_stack_frame_opens_its_own_call_site(cx: &mut TestAppContext) {
    let (_dir, root, view, vcx): (
        tempfile::TempDir,
        PathBuf,
        Entity<ExplorerView>,
        &mut VisualTestContext,
    ) = failure_window(cx);
    assert!(
        vcx.debug_bounds("stack-link-2").is_none(),
        "a framework frame is plain text"
    );
    click_start(vcx, "stack-link-3");
    wait_for(&view, vcx, |state: &ExplorerView| {
        state
            .tabs
            .active_tab()
            .is_some_and(|t: &crate::editor::Tab| t.path.ends_with("B.cs"))
    });
    assert_eq!(at(&view, vcx), (root.join("B.cs"), 6));
    click_start(vcx, "stack-link-4");
    vcx.run_until_parked();
    assert_eq!(at(&view, vcx), (root.join("B.cs"), 1), "the /_/ path");
    click_start(vcx, "stack-link-5");
    vcx.run_until_parked();
    let status: Option<String> =
        view.read_with(vcx, |s: &ExplorerView, _: &gpui::App| s.status.clone());
    assert_eq!(
        status.as_deref(),
        Some("Cannot open /nowhere/C.cs: not on this machine")
    );
}
