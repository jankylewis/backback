//! The right-click menu, as Rider's: a test's Run and Debug, and in the
//! editor's C# code Find Usages and its kin (BB-FEAT-125). A press outside
//! closes it; picking an item closes it and does it. While the debugger runs
//! a test, its row's red ■ stops it (BB-FEAT-081).

use std::path::PathBuf;

use bb_testkit::Fqn;
use bb_ui::bb_theme::Theme;
use gpui::{anchored, deferred, div, prelude::*, AnyElement, Context, Window};

use crate::{color, ExplorerView};

/// The open menu: the test it runs if any, whether it holds the code items,
/// and where the right-click was.
#[derive(Clone, Debug)]
pub(crate) struct TestMenu {
    pub(crate) test: Option<(PathBuf, Fqn)>,
    pub(crate) code: bool,
    pub(crate) at: gpui::Point<gpui::Pixels>,
}

type CodePick = crate::editor::code_menu::CodePick;

/// What a menu item does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Run,
    Debug,
    Code(CodePick),
}

/// `row` opens the menu of the test at `path`, `fqn` on a right-click.
pub(super) fn on_right_click(
    row: gpui::Stateful<gpui::Div>,
    (path, fqn): (PathBuf, Fqn),
    cx: &mut Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    row.on_mouse_down(
        gpui::MouseButton::Right,
        cx.listener(
            move |view: &mut ExplorerView,
                  event: &gpui::MouseDownEvent,
                  _: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                view.tests.menu = Some(TestMenu {
                    test: Some((path.clone(), fqn.clone())),
                    code: false,
                    at: event.position,
                });
                cx.stop_propagation();
                cx.notify();
            },
        ),
    )
}

/// The open menu, drawn over everything.
pub(crate) fn menu(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> Option<AnyElement> {
    let open: &TestMenu = view.tests.menu.as_ref()?;
    let body: gpui::Stateful<gpui::Div> =
        div()
            .id("test-menu")
            .debug_selector(|| "test-menu".to_owned())
            .py_1()
            .min_w(gpui::px(140.0))
            .bg(color(theme.overlay))
            .text_color(color(theme.text))
            .on_mouse_down_out(cx.listener(
                |view: &mut ExplorerView,
                 _: &gpui::MouseDownEvent,
                 _: &mut Window,
                 cx: &mut Context<ExplorerView>| {
                    view.tests.menu = None;
                    cx.notify();
                },
            ))
            .when(open.test.is_some(), |body: gpui::Stateful<gpui::Div>| {
                body.child(item("run", "▶ Run", Pick::Run, theme, cx))
                    .child(item("debug", "Debug", Pick::Debug, theme, cx))
            })
            .when(open.code, |body: gpui::Stateful<gpui::Div>| {
                body.children(crate::editor::code_menu::PICKS.map(|pick: CodePick| {
                    item(pick.key(), pick.label(), Pick::Code(pick), theme, cx)
                }))
            });
    Some(
        deferred(anchored().position(open.at).child(body.occlude()))
            .with_priority(2)
            .into_any_element(),
    )
}

fn item(
    key: &'static str,
    label: &'static str,
    pick: Pick,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    div()
        .id(key)
        .debug_selector(move || format!("test-menu-{key}"))
        .px_3()
        .py_1()
        .hover(move |style: gpui::StyleRefinement| style.bg(color(theme.surface)))
        .child(label)
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                let test: Option<(PathBuf, Fqn)> =
                    view.tests.menu.take().and_then(|open: TestMenu| open.test);
                match (pick, test) {
                    (Pick::Code(code), _) => code.act(view),
                    (Pick::Run, Some((path, fqn))) => {
                        crate::tests_panel::run_spec(view, path, fqn, window, cx);
                    }
                    (Pick::Debug, Some((path, fqn))) => {
                        crate::run::bb_debug::session::control::debug_test(
                            view, path, fqn, window, cx,
                        );
                    }
                    (Pick::Run | Pick::Debug, None) => {}
                }
                cx.notify();
            },
        ))
}

/// Whether a spec runs now, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Run {
    Idle,
    Running,
    /// The debugger runs it: its row shows a red ■ that stops (BB-FEAT-081).
    Debugging,
}

impl Run {
    pub(super) fn of(view: &ExplorerView, running: bool, fqn: &Fqn) -> Self {
        let debugged: bool = view.debug.live.is_some() && view.debug.test.as_ref() == Some(fqn);
        match (debugged, running) {
            (true, _) => Self::Debugging,
            (false, true) => Self::Running,
            (false, false) => Self::Idle,
        }
    }
}

/// The verdict mark, or while the debugger runs this spec a red ■ that
/// stops it, as Shift+F5 does (BB-FEAT-081).
pub(super) fn verdict(
    run: Run,
    (icon, ink): (&'static str, bb_ui::Rgb),
    fqn: &Fqn,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    if run != Run::Debugging {
        return div().text_color(color(ink)).child(icon).into_any_element();
    }
    let selector: String = format!("test-debug-stop-{}", fqn.as_str());
    div()
        .id("test-debug-stop")
        .debug_selector(move || selector)
        .cursor_pointer()
        .text_color(color(theme.error))
        .child("■")
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                cx.stop_propagation();
                crate::run::bb_debug::session::control::stop(view);
                cx.notify();
            },
        ))
        .into_any_element()
}
