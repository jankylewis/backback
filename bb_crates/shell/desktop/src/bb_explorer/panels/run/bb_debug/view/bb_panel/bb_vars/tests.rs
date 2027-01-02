//! BB-FEAT-134: a variable's value is copied by Cmd+C and by its menu.

use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

use super::super::tests::{note, paused};
use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig};
use crate::run::bb_debug::session::{Command, Note, Var};
use tokio::sync::mpsc::UnboundedReceiver;

fn clip(vcx: &mut VisualTestContext) -> Option<String> {
    vcx.run_until_parked();
    vcx.read_from_clipboard()
        .and_then(|item: gpui::ClipboardItem| item.text())
}

fn press(vcx: &mut VisualTestContext, name: &'static str, button: MouseButton) {
    vcx.run_until_parked();
    let at: gpui::Point<gpui::Pixels> = vcx
        .debug_bounds(name)
        .unwrap_or_else(|| panic!("no {name}"))
        .center();
    vcx.simulate_mouse_down(at, button, Modifiers::default());
    vcx.simulate_mouse_up(at, button, Modifiers::default());
    vcx.run_until_parked();
}

#[gpui::test]
fn a_variable_is_copied_by_cmd_c_and_by_its_menu(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = rig_with(cx, false, true, "class A {}\n");
    let vars: Vec<Var> = [("in_name", "\"MMTX-vt \\\"1\\\"\""), ("in_n", "42")]
        .map(|(name, value): (&str, &str)| Var {
            name: name.to_owned(),
            value: value.to_owned(),
            reference: 0,
        })
        .to_vec();
    let _commands: UnboundedReceiver<Command> = paused(&rig, vcx, vars);
    press(vcx, "debug-var-in_name", MouseButton::Left);
    vcx.simulate_keystrokes("cmd-c");
    assert_eq!(clip(vcx).as_deref(), Some("MMTX-vt \\\"1\\\""), "no quotes");
    press(vcx, "debug-var-in_n", MouseButton::Right);
    press(vcx, "var-copy-both", MouseButton::Left);
    assert_eq!(clip(vcx).as_deref(), Some("in_n = 42"));
    assert!(vcx.debug_bounds("var-menu").is_none(), "closed");
    press(vcx, "debug-var-in_name", MouseButton::Right);
    press(vcx, "var-copy-value", MouseButton::Left);
    assert_eq!(clip(vcx).as_deref(), Some("MMTX-vt \\\"1\\\""));
    // The program runs on: the keys go back to the editor.
    note(&rig, vcx, Note::Running);
    let editor: bool = vcx.update(|window: &mut gpui::Window, cx: &mut gpui::App| {
        rig.view.read(cx).editor_focus.is_focused(window)
    });
    assert!(editor);
}
