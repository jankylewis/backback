//! Which parts of the workspace window Settings turned on: the code
//! explorer, the tests explorer and the output pane (BB-FEAT-128).

use crate::{Pane, Typography};

impl Typography {
    /// Whether the tool window shows beside the editor: not turned off, and
    /// not dropped into a strip under it (BB-FEAT-129).
    #[must_use]
    pub fn beside_editor(&self) -> bool {
        self.shown.tool_window() && self.strips.owner_of(Pane::Explorer) == Pane::Explorer
    }
}

/// Each part on or off; all on by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    /// EXPLORER: the folders and files.
    pub explorer: bool,
    /// TESTS: the test projects.
    pub tests: bool,
    /// The output pane under the editor and the tool window.
    pub output: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            explorer: true,
            tests: true,
            output: true,
        }
    }
}

impl Shown {
    /// Whether the tool window shows: it holds at least one explorer.
    #[must_use]
    pub fn tool_window(self) -> bool {
        self.explorer || self.tests
    }

    /// The settings file value: the parts that are on, e.g. `explorer,output`.
    #[must_use]
    pub fn encode(self) -> String {
        [
            (self.explorer, "explorer"),
            (self.tests, "tests"),
            (self.output, "output"),
        ]
        .into_iter()
        .filter_map(|(on, name): (bool, &str)| on.then_some(name))
        .collect::<Vec<&str>>()
        .join(",")
    }

    /// Read [`Self::encode`]'s text; `None` for a part it does not know.
    #[must_use]
    pub fn decode(value: &str) -> Option<Self> {
        let mut out: Self = Self {
            explorer: false,
            tests: false,
            output: false,
        };
        for name in value.split(',').filter(|name: &&str| !name.is_empty()) {
            match name {
                "explorer" => out.explorer = true,
                "tests" => out.tests = true,
                "output" => out.output = true,
                _ => return None,
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::Shown;
    use crate::{Pane, Typography};

    #[test]
    fn every_on_off_mix_is_kept_and_an_older_file_shows_all() {
        for bits in 0..8_u8 {
            let shown: Shown = Shown {
                explorer: bits & 1 != 0,
                tests: bits & 2 != 0,
                output: bits & 4 != 0,
            };
            let saved: Typography = Typography {
                shown,
                ..Typography::default()
            };
            let read: Typography = Typography::decode(&saved.encode()).unwrap();
            assert_eq!(read.shown, shown);
            assert_eq!(shown.tool_window(), bits & 3 != 0);
        }
        let old: Typography = Typography::decode("backback settings v1\nside=left\n").unwrap();
        assert_eq!(old.shown, Shown::default());
        assert!(Typography::decode("backback settings v1\nshow=editor\n").is_err());
    }

    #[test]
    fn a_hidden_tool_window_gives_its_room_to_the_editor() {
        let mut t: Typography = Typography::default();
        let beside: f32 = t.editor_x(300.0);
        t.shown.explorer = false;
        assert_eq!(t.editor_x(300.0), beside, "TESTS still shows");
        t.shown.tests = false;
        assert_eq!(t.editor_x(300.0), t.gutter_width());
        t.shown.tests = true;
        t.strips
            .put_beside(Pane::Explorer, Pane::Output, crate::Half::Left);
        assert_eq!(t.editor_x(300.0), t.gutter_width(), "it is in a strip");
    }
}
