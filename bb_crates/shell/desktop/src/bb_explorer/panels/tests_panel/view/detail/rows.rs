//! The output pane's rows as drawn: the text, its selected part in the
//! theme's `selection`, and stack frames as links (BBEOD18).

use bb_ui::bb_theme::Theme;
use std::ops::Range;

use gpui::{div, prelude::*, px, AnyElement, Context, HighlightStyle, StyledText, Window};

use super::bb_select::OutputPane;
use super::mouse::PAD_PX;
use crate::editor::wrap::Row;
use crate::{color, ExplorerView};

/// Row `index` of the pane.
pub(super) fn row(
    view: &ExplorerView,
    index: usize,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let pane: &OutputPane = &view.tests.pane;
    let Some(at): Option<Row> = pane.row(index) else {
        return div().into_any_element();
    };
    let height: gpui::Pixels = px(crate::settings::typography(cx).line_height());
    // The text is as high as the row, so selected rows leave no gap.
    let el: gpui::Stateful<gpui::Div> = div()
        .id(("output-row", index))
        .h(height)
        .line_height(height)
        .pl(px(PAD_PX + at.indent))
        .whitespace_nowrap()
        .child(text(pane, &at, theme));
    let frame: Option<(std::path::PathBuf, usize)> =
        crate::tests_panel::navigation::frame_place(pane.line(at.line));
    match frame {
        Some(place) => link(el, &at, place, theme, cx),
        None => el.into_any_element(),
    }
}

/// The row's chars, as far as a line is drawn, with the selected ones marked.
fn text(pane: &OutputPane, at: &Row, theme: Theme) -> StyledText {
    let whole: String = pane.row_text(at);
    let shown: &str = crate::editor::rendered(&whole).0;
    let mut match_back: gpui::Rgba = color(theme.accent);
    match_back.a = 0.35;
    let selected: Option<(usize, usize)> = pane.selected_in(at);
    // The matches of Find, cut where the selection is.
    let (from, to): (usize, usize) = selected.unwrap_or((usize::MAX, usize::MAX));
    let mut marked: Vec<(Range<usize>, HighlightStyle)> = pane
        .found_in(at)
        .into_iter()
        .flat_map(|(start, end): (usize, usize)| [(start, end.min(from)), (start.max(to), end)])
        .filter(|(start, end): &(usize, usize)| start < end)
        .map(|part: (usize, usize)| mark(shown, part, match_back))
        .chain(selected.map(|part: (usize, usize)| {
            let (range, mut style): (Range<usize>, HighlightStyle) =
                mark(shown, part, color(theme.selection));
            // While Find is open it is the match Find stands on.
            if pane.find.is_some() {
                style.background_color = Some(color(theme.text).into());
                style.color = Some(color(theme.bg).into());
            }
            (range, style)
        }))
        .collect();

    marked.sort_by_key(|(range, _): &(Range<usize>, HighlightStyle)| range.start);
    StyledText::new(shown.to_owned()).with_highlights(marked)
}

/// The columns `from..to` of `text` on `back`.
fn mark(
    text: &str,
    (from, to): (usize, usize),
    back: gpui::Rgba,
) -> (Range<usize>, HighlightStyle) {
    let style: HighlightStyle = HighlightStyle {
        background_color: Some(back.into()),
        ..Default::default()
    };
    (byte_of(text, from)..byte_of(text, to), style)
}

/// The byte where char `column` of `text` starts; its end past the last.
fn byte_of(text: &str, column: usize) -> usize {
    text.char_indices()
        .nth(column)
        .map_or(text.len(), |(byte, _): (usize, char)| byte)
}

/// A stack frame with a source: a click that selected nothing opens it.
fn link(
    el: gpui::Stateful<gpui::Div>,
    at: &Row,
    (path, line): (std::path::PathBuf, usize),
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let name: String = if at.first {
        format!("stack-link-{}", at.line)
    } else {
        format!("stack-link-{}-{}", at.line, at.start)
    };
    el.debug_selector(move || name)
        .text_color(color(theme.accent))
        .cursor_pointer()
        .hover(|el: gpui::StyleRefinement| el.underline())
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                if view.tests.pane.selected_text().is_none() {
                    crate::tests_panel::navigation::jump_to(view, (&path, line), window, cx);
                }
                cx.notify();
            },
        ))
        .into_any_element()
}
