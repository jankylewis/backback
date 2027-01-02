//! The one-line text box every typed field uses (BB-BUG-057, BB-BUG-118):
//! Go to File, Find, Find in Files, a file's new name, the TESTS filter and
//! category, and the F2 name. Keys and mouse work as in a macOS text field.

mod bb_text;
mod draw;
mod step;
#[cfg(test)]
mod tests;

pub(crate) use bb_text::TextLine;
pub(crate) use draw::{draw, Names, Pick};

use super::{Field, QuickOpen, Toggle};

impl QuickOpen {
    /// One key press in the box: Tab, Up/Down and the Alt toggles are the
    /// box's own, the rest edits the field keys go to.
    pub(crate) fn press(&mut self, stroke: &gpui::Keystroke, cx: &mut gpui::App) {
        let (platform, alt): (bool, bool) = (stroke.modifiers.platform, stroke.modifiers.alt);
        match (stroke.key.as_str(), platform, alt) {
            ("tab", _, _) => self.next_field(stroke.modifiers.shift),
            ("up", _, _) => self.step(false),
            ("down", _, _) => self.step(true),
            ("c", false, true) => self.toggle(Toggle::Case),
            ("w", false, true) => self.toggle(Toggle::Word),
            ("x" | "r", false, true) => self.toggle(Toggle::Regex),
            _ => {
                if self.active_field().press(stroke, cx) {
                    self.edited();
                }
            }
        }
    }

    /// Type `text` in the field keys go to.
    #[cfg(test)]
    pub(crate) fn type_text(&mut self, text: &str) {
        self.active_field().insert(text);
        self.edited();
    }

    /// Backspace in the field keys go to.
    #[cfg(test)]
    pub(crate) fn backspace(&mut self) {
        self.active_field().backspace();
        self.edited();
    }

    /// A field that narrows the list starts it again from the top; Find in
    /// Files' text keeps the chosen place.
    fn edited(&mut self) {
        if self
            .find
            .as_ref()
            .is_none_or(|f: &super::places::FindFields| f.field != Field::Text)
        {
            self.selected = 0;
        }
    }
}
