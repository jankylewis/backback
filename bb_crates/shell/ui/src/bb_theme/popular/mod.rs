//! Ten popular themes (BB-FEAT-121).

mod bb_dark;
mod dark_more;
mod light;

use super::bb_choice::Row;
use super::{Rgb, Theme, ThemeKind};

/// The popular themes, in the order Settings lists them.
pub(super) static POPULAR: [Row; 10] = [
    ("dracula", bb_dark::DRACULA),
    ("nord", bb_dark::NORD),
    ("one-dark", bb_dark::ONE_DARK),
    ("monokai", bb_dark::MONOKAI),
    ("gruvbox-dark", dark_more::GRUVBOX_DARK),
    ("tokyo-night", dark_more::TOKYO_NIGHT),
    ("catppuccin-mocha", dark_more::CATPPUCCIN_MOCHA),
    ("solarized-dark", dark_more::SOLARIZED_DARK),
    ("solarized-light", light::SOLARIZED_LIGHT),
    ("github-light", light::GITHUB_LIGHT),
];
