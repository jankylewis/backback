//! Settings > Show (BB-FEAT-128): the code explorer, the tests explorer and
//! the output pane, each Off or On.

use bb_ui::{Shown, Typography};
use gpui::{div, prelude::*, px, App, Window};

use super::{button, change};

/// One part: its label, its buttons' name and where its switch is.
type Part = (&'static str, &'static str, fn(&mut Shown) -> &mut bool);

const PARTS: [Part; 3] = [
    ("Code explorer", "explorer", |s: &mut Shown| &mut s.explorer),
    ("Tests explorer", "tests", |s: &mut Shown| &mut s.tests),
    ("Output pane", "output", |s: &mut Shown| &mut s.output),
];

pub(super) fn rows(fonts: &Typography, theme: bb_ui::Theme) -> gpui::Div {
    let mut shown: Shown = fonts.shown;
    // Wide enough for the longest name in one line at any font size.
    let names: gpui::Pixels = px(fonts.size() * 9.0);
    let rows: Vec<gpui::Div> = PARTS
        .into_iter()
        .map(|part: Part| {
            let on: bool = *(part.2)(&mut shown);
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().w(names).whitespace_nowrap().child(part.0))
                .child(pick(part, false, on, theme))
                .child(pick(part, true, on, theme))
        })
        .collect();
    div().flex().flex_col().gap(px(6.0)).children(rows)
}

/// The part's Off (`to` false) or On button, marked when it is how it is.
fn pick(
    (_, name, switch): Part,
    to: bool,
    on: bool,
    theme: bb_ui::Theme,
) -> gpui::Stateful<gpui::Div> {
    let (word, key): (&str, &str) = if to { ("On", "on") } else { ("Off", "off") };
    button(
        format!("show-{name}-{key}").into(),
        word.into(),
        on == to,
        theme,
    )
    .on_click(move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        change(cx, |t: &mut Typography| *switch(&mut t.shown) = to);
    })
}
