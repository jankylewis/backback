//! Every theme reads, and every key reads back.

use super::*;

#[test]
fn default_is_dark() {
    assert_eq!(Theme::for_kind(None).kind, ThemeKind::Dark);
}

fn lin(v: u8) -> f64 {
    let s: f64 = f64::from(v) / 255.0;
    if s <= 0.039_28 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(c: Rgb) -> f64 {
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y): (f64, f64) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// BB-BUG-054: selected text reads (WCAG AA), and the selection shows.
#[test]
fn selected_text_reads_and_the_selection_shows_in_every_theme() {
    for theme in ThemeId::all().into_iter().map(ThemeId::theme) {
        let text: f64 = contrast(theme.text, theme.bg);
        assert!(text >= 4.5, "{}: text on bg {text:.2}", theme.name);
        let reads: f64 = contrast(theme.text, theme.selection);
        assert!(reads >= 4.5, "{}: text on selection {reads:.2}", theme.name);
        let shows: f64 = contrast(theme.selection, theme.bg);
        assert!(shows >= 1.2, "{}: selection on bg {shows:.2}", theme.name);
    }
}

/// BB-BUG-118: the text marked in a typed field, and the match Find stands
/// on, are `bg` on `text`: read, and seen on every ground.
#[test]
fn a_marked_text_shows_on_every_ground_in_every_theme() {
    for theme in ThemeId::all().into_iter().map(ThemeId::theme) {
        for ground in [theme.bg, theme.surface, theme.overlay] {
            let shows: f64 = contrast(theme.text, ground);
            assert!(shows >= 4.5, "{}: {ground:?} {shows:.2}", theme.name);
        }
    }
}

/// BB-FEAT-131: the new themes read everywhere text is drawn: 4.5:1 for
/// the colour themes, 7:1 (and plain text 15:1) for high contrast.
#[test]
fn every_colour_reads_in_the_colour_and_high_contrast_themes() {
    let [_, colours, contrasts]: [(&str, Vec<ThemeId>); 3] = ThemeId::groups();
    assert_eq!((colours.1.len(), contrasts.1.len()), (20, 10));
    for ((_, themes), least, plain) in [(colours, 4.5, 7.0), (contrasts, 7.0, 15.0)] {
        for theme in themes.into_iter().map(ThemeId::theme) {
            assert!(contrast(theme.text, theme.bg) >= plain, "{}", theme.name);
            assert!(contrast(theme.text, theme.selection) >= least);
            assert!(contrast(theme.comment, theme.bg) >= least, "{}", theme.name);
            let words: [Rgb; 9] = [
                theme.text_dim,
                theme.chosen,
                theme.accent,
                theme.error,
                theme.warn,
                theme.ok,
                theme.keyword,
                theme.string,
                theme.ty,
            ];
            for (word, ground) in words
                .into_iter()
                .flat_map(|w: Rgb| [theme.bg, theme.surface, theme.overlay].map(|g: Rgb| (w, g)))
            {
                let reads: f64 = contrast(word, ground);
                assert!(reads >= least, "{}: {word:?} {reads:.2}", theme.name);
            }
        }
    }
}

#[test]
fn hex_formats_two_digits_per_channel() {
    assert_eq!(DARK.bg.hex(), "#232136");
    assert_eq!(LIGHT.bg.hex(), "#faf4ed");
}

/// BB-FEAT-121: every theme has its own key and name, and its key
/// reads back to it.
#[test]
fn every_theme_key_reads_back_and_keys_and_names_are_unique() {
    for id in ThemeId::all() {
        assert_eq!(ThemeId::from_key(id.key()), Some(id));
        let same: usize = ThemeId::all()
            .iter()
            .filter(|other: &&ThemeId| {
                other.key() == id.key() || other.theme().name == id.theme().name
            })
            .count();
        assert_eq!(same, 1, "{} is not unique", id.key());
    }
    assert_eq!(ThemeId::from_key("neon"), None);
    let refused: Result<crate::Typography, crate::SettingsError> =
        crate::Typography::decode("backback settings v1\ntheme=neon\n");
    assert!(refused.is_err(), "an unknown theme is refused");
    for picked in ThemeId::all().into_iter().map(Some) {
        let saved: crate::Typography = crate::Typography {
            theme: picked,
            ..crate::Typography::default()
        };
        assert_eq!(crate::Typography::decode(&saved.encode()), Ok(saved));
    }
    assert_eq!(ThemeId::own(ThemeKind::Light).theme(), LIGHT);
    assert_eq!(ThemeId::own(ThemeKind::Dark).theme(), DARK);
}
