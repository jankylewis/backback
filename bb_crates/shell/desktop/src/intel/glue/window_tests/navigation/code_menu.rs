//! The editor's right-click menu in C# code (BB-FEAT-125): the click puts
//! the caret on the clicked word, and each item asks as its key does.

use super::super::bb_rig::{rig, Rig};
use crate::intel::bb_worker::protocol::{Ask, Ticket};
use crate::ExplorerView;
use gpui::{Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext};

/// Right-click on column `column` of line 0 (a mono font: equal columns),
/// then pick the item `key`.
fn pick(vcx: &mut VisualTestContext, column: f32, key: &str) {
    let text: gpui::Bounds<Pixels> = vcx.debug_bounds("editor-text-0").unwrap();
    let chars: f32 = 26.0; // "class A { void M() { x } }"
    let x: Pixels = text.origin.x + text.size.width * ((column + 0.5) / chars);
    let at: Point<Pixels> = Point::new(x, text.center().y);
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    vcx.run_until_parked();
    let item: gpui::Bounds<Pixels> = vcx
        .debug_bounds(format!("test-menu-{key}").leak())
        .expect("the code item shows");
    vcx.simulate_click(item.center(), Modifiers::default());
    vcx.run_until_parked();
}

#[gpui::test]
fn a_right_click_finds_the_usages_of_the_clicked_word(cx: &mut TestAppContext) {
    let (mut rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    assert!(vcx.debug_bounds("test-menu-run").is_none(), "no menu yet");
    pick(vcx, 15.0, "usages");
    let (_, ask): (Ticket, Ask) = rig.last_ask();
    assert!(
        matches!(ask, Ask::References(p) if (p.line, p.character) == (0, 15)),
        "Find Usages on M: {ask:?}"
    );
    assert!(
        vcx.debug_bounds("test-menu").is_none(),
        "the pick closed the menu"
    );
    assert!(
        vcx.debug_bounds("test-menu-run").is_none(),
        "no test here: no Run"
    );
    pick(vcx, 6.0, "definition");
    let (_, ask): (Ticket, Ask) = rig.last_ask();
    assert!(
        matches!(ask, Ask::Definition(p) if p.character == 6),
        "{ask:?}"
    );
    pick(vcx, 15.0, "implementation");
    let (_, ask): (Ticket, Ask) = rig.last_ask();
    assert!(matches!(ask, Ask::Implementation(_)), "{ask:?}");
    pick(vcx, 15.0, "rename");
    rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        assert!(v.intel.rename_input.is_some(), "Rename opened its box");
    });
}
