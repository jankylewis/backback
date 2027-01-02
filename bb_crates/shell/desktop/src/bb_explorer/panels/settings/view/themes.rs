//! The themes, each with a swatch of its colours, under their headings
//! (BB-FEAT-121, BB-FEAT-131).

use bb_ui::{ThemeId, Typography};
use gpui::{div, prelude::*, px, App, SharedString, Window};

use super::{button, heading, Click};
use crate::color;
use crate::settings::pick_theme;

/// The theme headings with their themes; Follow macOS comes first.
pub(super) fn rows(fonts: &Typography, theme: bb_ui::Theme) -> Vec<gpui::Div> {
    let system: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        pick_theme(cx, None);
    };
    let mut follow: Option<gpui::Stateful<gpui::Div>> = Some(
        button(
            "theme-system".into(),
            "Follow macOS".into(),
            fonts.theme.is_none(),
            theme,
        )
        .on_click(system),
    );
    ThemeId::groups()
        .into_iter()
        .flat_map(|(title, themes): (&'static str, Vec<ThemeId>)| {
            let picks: gpui::Div = div()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(follow.take())
                .children(
                    themes
                        .into_iter()
                        .map(|id: ThemeId| pick(id, fonts.theme == Some(id), theme)),
                );
            [heading(title, theme), picks]
        })
        .collect()
}

fn pick(id: ThemeId, on: bool, theme: bb_ui::Theme) -> gpui::Stateful<gpui::Div> {
    let look: bb_ui::Theme = id.theme();
    let swatch: gpui::Div = div()
        .size(px(12.0))
        .rounded(px(3.0))
        .border_2()
        .border_color(color(look.accent))
        .bg(color(look.bg));
    let id_text: SharedString = format!("theme-{}", id.key()).into();
    button(id_text, look.name.into(), on, theme)
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(swatch)
        .on_click(move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            pick_theme(cx, Some(id));
        })
}
