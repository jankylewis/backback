//! Script steps for live readback, mixed into `BB_KEYS` with the keys:
//! `wait:ready`, `wait:servers`, `wait:answer`, `wait:tests`, `sleep:<ms>`,
//! `goto:<line>:<col>` (1-based),
//! `hover:<line>:<col>` (a real mouse move), `click:<line>:<col>` (a real
//! click; `cmdhover`/`cmdclick` hold Cmd; `clickpast:<line>` clicks right of
//! the line's end), `mark:<name>` (prints a line a capture script waits for, then
//! pauses), `state` (prints what the window shows), `testopen:<name>` /
//! `testrun:<name>` (the first spec whose name holds `name`: a row click /
//! its ▶), `teststop` (the ■), `open:<path>` (a file under the root), `tabmenu:<n>:<row>`
//! (tab `n`'s right-click menu row, e.g. `close-others`, `pin`), `pressat:<x>:<y>`
//! (a left press at a window point), `drag:<x>,<y>:<x>,<y>` (a left drag), `size` (prints the window size), `crash:panic`
//! (a real panic on the UI thread, BBEOD42: its servers must still end), `wait:go`
//! (until the file `BB_KEYS_GO` names exists: the caller saw what it waited for,
//! BB-GAT-020). Keys and
//! mouse go through the window's own dispatch.

use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

mod bb_pointer;
mod state;
mod test_steps;
#[path = "waits/bb_waits.rs"]
mod waits;

use crate::ExplorerView;
use waits::{pause, ready, tests_listed, wait, wait_go};

/// Run one step; `false` when it is not a script step.
pub(crate) async fn run(
    step: &str,
    view: &WeakEntity<ExplorerView>,
    cx: &mut AsyncWindowContext,
) -> bool {
    let parts: Vec<&str> = step.split(':').collect();
    match parts.as_slice() {
        // `wait:servers` is Roslyn alone now (C# only).
        ["wait", "ready" | "servers"] => wait(view, cx, ready, true).await,
        ["wait", "tests"] => wait(view, cx, tests_listed, false).await,
        ["wait", "go"] => wait_go(cx).await,
        ["wait", "answer"] => {
            wait(
                view,
                cx,
                |v: &ExplorerView| v.intel.in_flight.is_empty(),
                false,
            )
            .await;
        }
        ["sleep", ms] => pause(cx, ms.parse::<u64>().unwrap_or(0)).await,
        ["goto", line, col] => goto(view, cx, (number(line), number(col))),
        ["hover", line, col] => bb_pointer::hover(view, cx, (number(line), number(col)), false),
        ["click", line, col] => bb_pointer::click(view, cx, (number(line), number(col)), false),
        ["cmdhover", line, col] => bb_pointer::hover(view, cx, (number(line), number(col)), true),
        ["cmdclick", line, col] => bb_pointer::click(view, cx, (number(line), number(col)), true),
        ["rclick", line, col] => bb_pointer::right_click(view, cx, (number(line), number(col))),
        ["clickpast", line] => bb_pointer::click_past(view, cx, number(line)),
        ["pressat", x, y] => bb_pointer::press_at(cx, (pixels(x), pixels(y))),
        ["drag", from, to] => test_steps::drag(cx, from, to).await,
        ["size"] => size(cx),
        ["crash", "panic"] => crash(),
        ["mark", name] => {
            eprintln!("bb_mark {name}");
            pause(cx, 1_500).await;
        }
        ["state"] => state::state(view, cx),
        ["tests"] => tests(view, cx, false),
        ["tests", "expand"] => tests(view, cx, true),
        ["testopen", name] => test_steps::open(view, cx, name),
        ["testrun", name] => test_steps::run(view, cx, name),
        ["teststop"] => test_steps::stop(view, cx),
        ["testbuild", name] => test_steps::build(view, cx, name),
        ["menupick", key] => test_steps::menu_pick(view, cx, key),
        ["open", relative] => open(view, cx, relative),
        ["tabmenu", n, row] => tab_menu(view, cx, number(n), row),
        _ => return false,
    }
    true
}

fn size(cx: &mut AsyncWindowContext) {
    let _gone: gpui::Result<()> = cx.update(|window: &mut Window, _: &mut gpui::App| {
        let size: gpui::Size<gpui::Pixels> = window.viewport_size();
        eprintln!(
            "bb_size_state w={} h={}",
            f32::from(size.width),
            f32::from(size.height)
        );
    });
}

/// `crash:panic`: a real panic on the UI thread, as a bug would raise one.
#[allow(
    clippy::panic,
    reason = "the crash:panic readback step panics on purpose (BBEOD42)"
)]
fn crash() -> ! {
    eprintln!("bb_crash panic");
    std::panic::panic_any(String::from("bb_script crash:panic"))
}

fn tests(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, expand: bool) {
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| {
            if expand {
                let path: Option<std::path::PathBuf> =
                    v.tests.model.projects().keys().next().cloned();
                if let Some(path) = path {
                    crate::tests_panel::toggle_project(v, path, window, cx);
                }
            } else {
                crate::tests_panel::open(v, window, cx);
            }
        },
    );
}

/// `tabmenu:<n>:<row>`: what that row of tab `n`'s menu does (`n` is
/// 1-based in the step; [`number`] made it 0-based).
fn tab_menu(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, n: usize, row: &str) {
    let Some(item): Option<crate::editor::TabMenuItem> = crate::editor::tab_menu_item(row) else {
        eprintln!("bb_script no tab menu row {row}");
        return;
    };
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, _: &mut Window, cx: &mut Context<ExplorerView>| {
            crate::editor::apply_tab_menu(v, n, item);
            cx.notify();
        },
    );
}

/// `open:<path>`: open a file under the window's root, as a click does.
fn open(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, relative: &str) {
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| {
            let file: std::path::PathBuf = v.root.join(relative);
            v.open_file(&file, window, cx);
        },
    );
}

/// A window coordinate in points; a bad one is 0.
fn pixels(text: &str) -> f32 {
    text.parse::<f32>().unwrap_or(0.0)
}

fn number(text: &str) -> usize {
    text.parse::<usize>().unwrap_or(1).saturating_sub(1)
}

fn goto(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, (line, col): (usize, usize)) {
    let _gone: gpui::Result<()> = view.update(
        cx,
        |v: &mut ExplorerView, cx: &mut Context<ExplorerView>| {
            let target: Option<bb_text::CharIdx> = v
                .tabs
                .active()
                .and_then(|doc: &bb_text::Document| doc.line_start(line))
                .map(|start: bb_text::CharIdx| {
                    bb_text::CharIdx::new(start.raw().saturating_add(col))
                });
            if let (Some(doc), Some(at)) = (v.tabs.active_mut(), target) {
                if doc.set_cursor(at).is_ok() {
                    crate::editor::wrap::reveal(&v.tabs, line, gpui::ScrollStrategy::Center);
                }
            }
            cx.notify();
        },
    );
}
