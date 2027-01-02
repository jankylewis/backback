//! Drawing a [`TextLine`] and its mouse: a press puts the caret, a drag
//! selects, two clicks take a word, three the whole text, Shift+press
//! extends. A wider text scrolls, caret in sight (BB-BUG-113).

use std::{cell::RefCell, rc::Rc};

use gpui::{canvas, div, point, prelude::*, px, size, AnyElement, App, Bounds, Context};
use gpui::{DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
use gpui::{Pixels, Point, TextAlign, TextRun, WeakEntity, Window};

use super::TextLine;
use crate::editor::Columns;
use crate::{color, ExplorerView};

/// The box a mouse event is for; it also makes keys go to that box.
pub(crate) type Pick = fn(&mut ExplorerView) -> Option<&mut TextLine>;

/// What a box is called in tests, and its dim text while it is empty.
#[derive(Clone, Copy)]
pub(crate) struct Names {
    pub(crate) text: &'static str,
    pub(crate) caret: &'static str,
    pub(crate) hint: &'static str,
}

/// How the line was last drawn; a clone draws the same box.
#[derive(Clone, Default)]
pub(crate) struct Look(Rc<RefCell<Drawn>>);

#[derive(Default)]
struct Drawn {
    columns: Option<Columns>,
    bounds: Bounds<Pixels>,
    scroll: f32,
    selecting: bool,
}

impl Look {
    /// The byte of the text nearest to `at`.
    fn byte_at(&self, at: Point<Pixels>) -> usize {
        let drawn: std::cell::Ref<'_, Drawn> = self.0.borrow();
        let x: f32 = f32::from(at.x - drawn.bounds.left()) + drawn.scroll;
        drawn
            .columns
            .as_ref()
            .map_or(0, |columns: &Columns| columns.byte_at(x))
    }

    fn selecting(&self) -> bool {
        self.0.borrow().selecting
    }
}

/// The box: as wide as its text or hint, and more or less as its row has
/// room. `active` draws the caret and the selection.
pub(crate) fn draw(
    line: &TextLine,
    names: Names,
    active: bool,
    pick: Pick,
    (theme, cx): (bb_ui::bb_theme::Theme, &Context<ExplorerView>),
) -> gpui::Div {
    let shown: Shown = Shown {
        text: line.to_string(),
        caret: line.caret(),
        selection: line.selection(),
        active,
        look: line.look.clone(),
        caret_name: names.caret,
        theme,
    };
    div()
        .debug_selector(move || names.text.to_owned())
        .relative()
        .flex_auto()
        .min_w(px(8.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .cursor_text()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(
                move |view: &mut ExplorerView,
                      event: &MouseDownEvent,
                      _: &mut Window,
                      cx: &mut Context<ExplorerView>| {
                    press(pick(view), event);
                    cx.notify();
                },
            ),
        )
        .child(room(line, names.hint).text_color(color(theme.text_dim)))
        .child(text(shown, pick, cx.weak_entity()))
}

/// The hint, or the text unseen: it gives the box its size.
fn room(line: &TextLine, hint: &str) -> gpui::Div {
    if line.is_empty() {
        div().child(format!("{hint} "))
    } else {
        div().invisible().child(format!("{} ", &**line))
    }
}

fn press(line: Option<&mut TextLine>, event: &MouseDownEvent) {
    let Some(line): Option<&mut TextLine> = line else {
        return;
    };
    let at: usize = line.look.byte_at(event.position);
    match event.click_count {
        0 | 1 => line.caret_at(at, event.modifiers.shift),
        2 => line.select_word(at),
        _ => line.select_all(),
    }
    line.look.0.borrow_mut().selecting = event.click_count <= 1;
}

/// What one frame draws.
struct Shown {
    text: String,
    caret: usize,
    selection: (usize, usize),
    active: bool,
    look: Look,
    caret_name: &'static str,
    theme: bb_ui::bb_theme::Theme,
}

fn text(shown: Shown, pick: Pick, view: WeakEntity<ExplorerView>) -> impl IntoElement {
    let look: Look = shown.look.clone();
    canvas(
        move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            layout(&shown, bounds, window, cx)
        },
        move |bounds: Bounds<Pixels>,
              caret: Option<AnyElement>,
              window: &mut Window,
              cx: &mut App| {
            paint(&look, bounds, window, cx);
            if let Some(mut caret) = caret {
                caret.paint(window, cx);
            }
            follow(look, pick, view, window);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Shape the text, scroll its caret into the box, and place the caret.
fn layout(
    shown: &Shown,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let columns: Columns = shape(shown, window);
    let x: f32 = columns.x_at_byte(shown.caret);
    let caret_w: f32 = crate::editor::CARET_W;
    let room: f32 = (f32::from(bounds.size.width) - caret_w).max(0.0);
    let most: f32 = (columns.x_at_byte(shown.text.len()) - room).max(0.0);
    let scroll: f32 = {
        let mut drawn: std::cell::RefMut<'_, Drawn> = shown.look.0.borrow_mut();
        let scroll: f32 = drawn.scroll.min(x).max(x - room).clamp(0.0, most);
        drawn.scroll = scroll;
        drawn.bounds = bounds;
        drawn.columns = Some(columns);
        scroll
    };
    shown.active.then(|| {
        let name: &'static str = shown.caret_name;
        let mut caret: AnyElement = div()
            .debug_selector(move || name.to_owned())
            .w(px(caret_w))
            .h(bounds.size.height)
            .bg(color(shown.theme.text))
            .into_any_element();
        let at: Point<Pixels> = point(bounds.left() + px(x - scroll), bounds.top());
        caret.prepaint_as_root(at, size(px(caret_w), bounds.size.height).into(), window, cx);
        caret
    })
}

/// The text in the font of its place, the selection as its background.
fn shape(shown: &Shown, window: &Window) -> Columns {
    let (style, theme): (gpui::TextStyle, bb_ui::bb_theme::Theme) =
        (window.text_style(), shown.theme);
    let (start, end): (usize, usize) = shown.selection;
    let parts: [(usize, bool); 3] = [
        (start, false),
        (end - start, shown.active),
        (shown.text.len() - end, false),
    ];
    let runs: Vec<TextRun> = parts
        .into_iter()
        .filter(|(len, _): &(usize, bool)| *len > 0)
        .map(|(len, selected): (usize, bool)| TextRun {
            // Swapped: some themes' `selection` is a popup's ground.
            color: color(if selected { theme.bg } else { theme.text }).into(),
            background_color: selected.then(|| color(theme.text).into()),
            ..style.to_run(len)
        })
        .collect();
    let size: Pixels = style.font_size.to_pixels(window.rem_size());
    Columns::of_runs(window, &shown.text, size, &runs)
}

fn paint(look: &Look, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let drawn: std::cell::Ref<'_, Drawn> = look.0.borrow();
    if let Some(columns) = &drawn.columns {
        let from: Point<Pixels> = point(bounds.left() - px(drawn.scroll), bounds.top());
        columns.paint((from, bounds.size.height, TextAlign::Left), window, cx);
    }
}

/// While the button is down the selection follows the mouse anywhere.
fn follow(look: Look, pick: Pick, view: WeakEntity<ExplorerView>, window: &mut Window) {
    if !look.selecting() {
        return;
    }
    let released: Look = look.clone();
    window.on_mouse_event(
        move |event: &MouseMoveEvent, phase: DispatchPhase, _: &mut Window, cx: &mut App| {
            if phase != DispatchPhase::Capture || !look.selecting() {
                return;
            }
            if !event.dragging() {
                look.0.borrow_mut().selecting = false;
                return;
            }
            let at: usize = look.byte_at(event.position);
            let _gone: gpui::Result<()> = view.update(
                cx,
                |view: &mut ExplorerView, cx: &mut Context<ExplorerView>| {
                    if let Some(line) = pick(view) {
                        line.caret_at(at, true);
                    }
                    cx.notify();
                },
            );
        },
    );
    window.on_mouse_event(
        move |_: &MouseUpEvent, _: DispatchPhase, _: &mut Window, _: &mut App| {
            released.0.borrow_mut().selecting = false;
        },
    );
}
