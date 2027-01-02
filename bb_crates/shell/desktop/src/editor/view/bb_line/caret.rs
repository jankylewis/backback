//! One shaped line: the x of every column and the column under every x.
//! The caret, a click, a popup and a hover all read it, so each agrees with
//! the glyphs on screen (BB-UIX-001: never a constant char width).

use gpui::{px, App, Pixels, Point, ShapedLine, SharedString, TextAlign, TextRun, Window};

/// The caret quad: thin, so it never covers a glyph.
pub(crate) const CARET_W: f32 = 2.0;

/// Chars of a line that are drawn and measured: VS Code's
/// `editor.stopRenderingLineAfter` default. Past it a line ends in `…`; the
/// document keeps every char (BB-PRF-004: a 229 000-char line took 31 s a key).
pub(crate) const RENDER_CAP: usize = 10_000;

/// `text` up to [`RENDER_CAP`] chars, and whether it was cut.
pub(crate) fn rendered(text: &str) -> (&str, bool) {
    match text.char_indices().nth(RENDER_CAP) {
        Some((byte, _)) => (text.get(..byte).unwrap_or(text), true),
        None => (text, false),
    }
}

/// A line's text laid out exactly as the row paints it.
pub(crate) struct Columns {
    line: ShapedLine,
    text: String,
}

impl Columns {
    /// Shape `text` (one line, no line break) in the editor font.
    pub(crate) fn shape(window: &Window, text: &str, fonts: &bb_ui::Typography) -> Columns {
        let (text, _cut): (&str, bool) = rendered(text);
        let run: TextRun = TextRun {
            len: text.len(),
            font: gpui::font(fonts.family.clone()),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        Columns::of_runs(window, text, px(fonts.size()), &[run])
    }

    /// Shape `text` in `runs`, which cover it, at `size`.
    pub(crate) fn of_runs(window: &Window, text: &str, size: Pixels, runs: &[TextRun]) -> Columns {
        let line: ShapedLine =
            window
                .text_system()
                .shape_line(SharedString::from(text.to_owned()), size, runs, None);
        Columns {
            line,
            text: text.to_owned(),
        }
    }

    /// The x, from the text's left edge, of the boundary before `column`.
    pub(crate) fn x_of(&self, column: usize) -> f32 {
        let byte: usize = self
            .text
            .char_indices()
            .nth(column)
            .map_or(self.text.len(), |(byte, _): (usize, char)| byte);
        self.x_at_byte(byte)
    }

    /// The x of the boundary before byte `byte`.
    pub(crate) fn x_at_byte(&self, byte: usize) -> f32 {
        f32::from(self.line.x_for_index(byte))
    }

    /// Paint the text and its runs' backgrounds from `from`.
    pub(crate) fn paint(
        &self,
        (from, height, align): (Point<Pixels>, Pixels, TextAlign),
        window: &mut Window,
        cx: &mut App,
    ) {
        let _back: gpui::Result<()> = self
            .line
            .paint_background(from, height, align, None, window, cx);
        let _text: gpui::Result<()> = self.line.paint(from, height, align, None, window, cx);
    }

    /// The column of the char drawn under `x`; none left of the text or past
    /// its end (BB-BUG-106: hover only on what the mouse is on).
    pub(crate) fn char_under(&self, x: f32) -> Option<usize> {
        if x < 0.0 || x >= f32::from(self.line.width) {
            return None;
        }
        let column: usize = self.column_at(x);
        Some(if self.x_of(column) > x {
            column.saturating_sub(1)
        } else {
            column
        })
    }

    /// The column whose boundary is nearest to `x` (from the text's left edge).
    pub(crate) fn column_at(&self, x: f32) -> usize {
        let byte: usize = self.byte_at(x);
        self.text
            .char_indices()
            .take_while(|(start, _): &(usize, char)| *start < byte)
            .count()
    }

    /// The byte whose boundary is nearest to `x`.
    pub(crate) fn byte_at(&self, x: f32) -> usize {
        let mut byte: usize = self.line.closest_index_for_x(px(x.max(0.0)));
        // gpui returns the line end for any x past the LAST glyph's start, so
        // a click on the left half of the last char would land after it.
        if byte == self.text.len() {
            if let Some((last, _)) = self.text.char_indices().last() {
                let start: f32 = f32::from(self.line.x_for_index(last));
                if x < f32::midpoint(start, f32::from(self.line.width)) {
                    byte = last;
                }
            }
        }
        byte
    }
}
