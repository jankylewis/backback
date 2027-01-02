//! backback's own colour and high-contrast themes (BB-FEAT-131), one row of
//! sixteen colours each.

#[allow(clippy::unreadable_literal, reason = "a colour reads as rrggbb")]
mod bb_contrast;
#[allow(clippy::unreadable_literal, reason = "a colour reads as rrggbb")]
mod colours;

pub(super) use bb_contrast::CONTRAST;
pub(super) use colours::COLOURS;

use super::bb_choice::Row;
use super::ThemeKind::{self, Dark, Light};
use super::{Rgb, Theme};

/// `0xrrggbb` as a colour.
const fn rgb(hex: u32) -> Rgb {
    let [_, r, g, b]: [u8; 4] = hex.to_be_bytes();
    Rgb::new(r, g, b)
}

/// A theme from its sixteen colours; the icons take theirs from them.
const fn tint(key: &'static str, name: &'static str, kind: ThemeKind, colours: [u32; 16]) -> Row {
    let [bg, surface, overlay, border, text, dim, pink, accent, selection, error, warn, ok, keyword, string, comment, ty]: [u32; 16] = colours;
    let theme: Theme = Theme {
        name,
        kind,
        bg: rgb(bg),
        surface: rgb(surface),
        overlay: rgb(overlay),
        border: rgb(border),
        text: rgb(text),
        text_dim: rgb(dim),
        ignored: rgb(pink),
        chosen: rgb(pink),
        accent: rgb(accent),
        selection: rgb(selection),
        error: rgb(error),
        warn: rgb(warn),
        ok: rgb(ok),
        keyword: rgb(keyword),
        string: rgb(string),
        comment: rgb(comment),
        ty: rgb(ty),
        icon_csharp: rgb(accent),
        icon_markdown: rgb(ty),
        icon_folder: rgb(warn),
        icon_project: rgb(pink),
        icon_file: rgb(dim),
    };
    (key, theme)
}
