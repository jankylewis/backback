//! Which theme the user picked in Settings (BB-FEAT-121): backback's own
//! dark and light, and ten popular ones. Saved by its key.

use super::{dark_more, dark_popular, light_popular, Theme, ThemeKind, DARK, LIGHT};

/// One of the themes Settings offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    /// backback dark, the default.
    BackbackDark,
    /// backback light.
    BackbackLight,
    /// Dracula.
    Dracula,
    /// Nord.
    Nord,
    /// One Dark.
    OneDark,
    /// Monokai.
    Monokai,
    /// Gruvbox Dark.
    GruvboxDark,
    /// Tokyo Night.
    TokyoNight,
    /// Catppuccin Mocha.
    CatppuccinMocha,
    /// Solarized Dark.
    SolarizedDark,
    /// Solarized Light.
    SolarizedLight,
    /// GitHub Light.
    GithubLight,
}

impl ThemeId {
    /// Every theme, in the order Settings lists them.
    pub const ALL: [Self; 12] = [
        Self::BackbackDark,
        Self::BackbackLight,
        Self::Dracula,
        Self::Nord,
        Self::OneDark,
        Self::Monokai,
        Self::GruvboxDark,
        Self::TokyoNight,
        Self::CatppuccinMocha,
        Self::SolarizedDark,
        Self::SolarizedLight,
        Self::GithubLight,
    ];

    /// The colours.
    #[must_use]
    pub const fn theme(self) -> Theme {
        match self {
            Self::BackbackDark => DARK,
            Self::BackbackLight => LIGHT,
            Self::Dracula => dark_popular::DRACULA,
            Self::Nord => dark_popular::NORD,
            Self::OneDark => dark_popular::ONE_DARK,
            Self::Monokai => dark_popular::MONOKAI,
            Self::GruvboxDark => dark_more::GRUVBOX_DARK,
            Self::TokyoNight => dark_more::TOKYO_NIGHT,
            Self::CatppuccinMocha => dark_more::CATPPUCCIN_MOCHA,
            Self::SolarizedDark => dark_more::SOLARIZED_DARK,
            Self::SolarizedLight => light_popular::SOLARIZED_LIGHT,
            Self::GithubLight => light_popular::GITHUB_LIGHT,
        }
    }

    /// The name in the settings file; it never changes once shipped.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::BackbackDark => "dark",
            Self::BackbackLight => "light",
            Self::Dracula => "dracula",
            Self::Nord => "nord",
            Self::OneDark => "one-dark",
            Self::Monokai => "monokai",
            Self::GruvboxDark => "gruvbox-dark",
            Self::TokyoNight => "tokyo-night",
            Self::CatppuccinMocha => "catppuccin-mocha",
            Self::SolarizedDark => "solarized-dark",
            Self::SolarizedLight => "solarized-light",
            Self::GithubLight => "github-light",
        }
    }

    /// The theme saved under `key`, if any.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id: &Self| id.key() == key)
    }

    /// backback's own theme for a kind (the View menu's light/dark toggle).
    #[must_use]
    pub const fn own(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Dark => Self::BackbackDark,
            ThemeKind::Light => Self::BackbackLight,
        }
    }
}
