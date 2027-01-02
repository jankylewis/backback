//! Which theme the user picked in Settings: backback's own dark and light,
//! ten popular ones (BB-FEAT-121), and the colour and high-contrast ones
//! (BB-FEAT-131). Saved by its key.

use super::{more, popular, Theme, ThemeKind, DARK, LIGHT};

/// A theme with its name in the settings file; that name never changes once
/// shipped.
pub(super) type Row = (&'static str, Theme);

/// backback's own two; dark is the default.
static OWN_DARK: Row = ("dark", DARK);
static OWN_LIGHT: Row = ("light", LIGHT);

/// One of the themes Settings offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeId(&'static Row);

impl ThemeId {
    /// Every theme under its Settings heading, in the order listed.
    #[must_use]
    pub fn groups() -> [(&'static str, Vec<Self>); 3] {
        let first: Vec<Self> = [&OWN_DARK, &OWN_LIGHT]
            .into_iter()
            .chain(&popular::POPULAR)
            .map(Self)
            .collect();
        [
            ("Theme", first),
            ("Colours", more::COLOURS.iter().map(Self).collect()),
            ("High contrast", more::CONTRAST.iter().map(Self).collect()),
        ]
    }

    /// Every theme, in the order Settings lists them.
    #[must_use]
    pub fn all() -> Vec<Self> {
        Self::groups()
            .into_iter()
            .flat_map(|(_, themes): (&str, Vec<Self>)| themes)
            .collect()
    }

    /// The colours.
    #[must_use]
    pub const fn theme(self) -> Theme {
        self.0 .1
    }

    /// The name in the settings file.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.0 .0
    }

    /// The theme saved under `key`, if any.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::all().into_iter().find(|id: &Self| id.key() == key)
    }

    /// backback's own theme for a kind (the View menu's light/dark toggle).
    #[must_use]
    pub fn own(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Dark => Self(&OWN_DARK),
            ThemeKind::Light => Self(&OWN_LIGHT),
        }
    }
}
