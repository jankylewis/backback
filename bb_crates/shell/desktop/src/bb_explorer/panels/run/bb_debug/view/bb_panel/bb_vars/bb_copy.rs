//! Copying a variable while paused (BB-FEAT-134): a click picks a row and
//! Cmd+C copies its value; a right-click offers Copy Value and Copy Name =
//! Value. A text value is copied without the quotes it is shown in.

use bb_ui::bb_theme::Theme;
use gpui::{anchored, deferred, div, prelude::*, AnyElement, ClickEvent, ClipboardItem, Context};
use gpui::{FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, Window};

use crate::run::bb_debug::session::control::{Live, Phase};
use crate::run::bb_debug::session::Var;
use crate::{color, ExplorerView};

/// The picked row, the open menu, and the rows' key focus.
#[derive(Debug, Default)]
pub(crate) struct VarCopy {
    /// The picked row, by its path of names.
    picked: Option<String>,
    /// Where the right-click menu is open, and for what.
    menu: Option<(Point<Pixels>, Var)>,
    focus: Option<FocusHandle>,
}

impl VarCopy {
    /// Whether the row at `path` is the picked one.
    pub(in super::super) fn lights(&self, path: &str) -> bool {
        self.picked.as_deref() == Some(path)
    }
}

/// The value as another program wants it: a text without its quotes.
pub(super) fn plain(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|rest: &str| rest.strip_suffix('"'))
        .unwrap_or(value)
}

/// The variables shown now; none unless the program is paused.
fn shown(view: &ExplorerView) -> Option<&[Var]> {
    let live: &Live = view.debug.live.as_ref().filter(|l: &&Live| !l.hidden)?;
    match &live.phase {
        Phase::Stopped { vars, .. } => Some(vars),
        Phase::Building | Phase::Running => None,
    }
}

/// Before each draw: the keys never stay with variables that are gone.
pub(crate) fn keep_keys(
    view: &mut ExplorerView,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let gone: bool = shown(view).is_none();
    let copy: &mut VarCopy = &mut view.debug.copy;
    let focus: &FocusHandle = copy.focus.get_or_insert_with(|| cx.focus_handle());
    if gone {
        copy.menu = None;
        if focus.is_focused(window) {
            window.focus(&view.editor_focus, cx);
        }
    }
}

/// Pick the row at `path`: it is lit and Cmd+C copies it.
pub(super) fn pick(
    view: &mut ExplorerView,
    path: &str,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    view.debug.copy.picked = Some(path.to_owned());
    if let Some(focus) = &view.debug.copy.focus {
        window.focus(focus, cx);
    }
}

/// A right-click on a row picks it and opens its menu.
pub(super) fn on_right_click(
    row: gpui::Stateful<gpui::Div>,
    (path, var): (String, Var),
    cx: &mut Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    row.on_mouse_down(
        MouseButton::Right,
        cx.listener(
            move |view: &mut ExplorerView,
                  event: &MouseDownEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                pick(view, &path, window, cx);
                view.debug.copy.menu = Some((event.position, var.clone()));
                cx.stop_propagation();
                cx.notify();
            },
        ),
    )
}

/// The column with its keys and, when open, its menu.
pub(in super::super) fn column(
    view: &ExplorerView,
    column: gpui::Div,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    let copy: &VarCopy = &view.debug.copy;
    column
        .when_some(copy.focus.as_ref(), gpui::InteractiveElement::track_focus)
        .on_key_down(cx.listener(key))
        .children(menu(copy, view.theme, cx))
}

fn key(
    view: &mut ExplorerView,
    event: &KeyDownEvent,
    _: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if event.keystroke.key != "c" || !event.keystroke.modifiers.platform {
        return;
    }
    let value: Option<String> = shown(view).and_then(|vars: &[Var]| {
        let picked: &String = view.debug.copy.picked.as_ref()?;
        let rows: Vec<super::Row> = view.debug.tree.rows(vars);
        let row: super::Row = rows
            .into_iter()
            .find(|row: &super::Row| row.path == *picked)?;
        Some(plain(&row.var.value).to_owned())
    });
    if let Some(value) = value {
        cx.write_to_clipboard(ClipboardItem::new_string(value));
    }
    cx.stop_propagation();
}

fn menu(copy: &VarCopy, theme: Theme, cx: &mut Context<ExplorerView>) -> Option<AnyElement> {
    let (at, var): &(Point<Pixels>, Var) = copy.menu.as_ref()?;
    let value: String = plain(&var.value).to_owned();
    let both: String = format!("{} = {}", var.name, var.value);
    let body: gpui::Stateful<gpui::Div> = div()
        .id("var-menu")
        .debug_selector(|| "var-menu".to_owned())
        .py_1()
        .bg(color(theme.overlay))
        .text_color(color(theme.text))
        .border_1()
        .border_color(color(theme.border))
        .on_mouse_down_out(cx.listener(
            |view: &mut ExplorerView,
             _: &MouseDownEvent,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                view.debug.copy.menu = None;
                cx.notify();
            },
        ))
        .child(item(("var-copy-value", "Copy Value"), value, theme, cx))
        .child(item(
            ("var-copy-both", "Copy Name = Value"),
            both,
            theme,
            cx,
        ));
    Some(
        deferred(anchored().position(*at).child(body.occlude()))
            .with_priority(2)
            .into_any_element(),
    )
}

fn item(
    (id, label): (&'static str, &'static str),
    text: String,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .px_3()
        .py_1()
        .cursor_pointer()
        .hover(move |style: gpui::StyleRefinement| style.bg(color(theme.surface)))
        .child(label)
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                view.debug.copy.menu = None;
                cx.notify();
            },
        ))
}
