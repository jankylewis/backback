//! The box's typed lines: the query, and Find in Files' "in" and "files"
//! fields. Only the field keys go to draws the caret (BB-BUG-057). Find in
//! Files also shows Rider's scope buttons and its Cc, W and .* toggles.

use gpui::{div, prelude::*, px};

use gpui::Context;

use super::super::bb_model::{split_at, Field, FindFields, Scope, Toggle};
use super::super::QuickOpen;
use crate::intel::view::{after_caret, before_caret};
use crate::{color, ExplorerView};

type Theme = bb_ui::bb_theme::Theme;

/// The query line; for Find in Files, its three fields and a key hint.
pub(super) fn query_lines(
    quick: &QuickOpen,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    if quick.file_find().is_some() {
        return super::file::query_line(quick, theme, cx);
    }
    let Some(fields): Option<&FindFields> = quick.fields() else {
        let title: String = format!("{}: ", quick.title());
        return div().child(line(&title, quick.split(), true, None, theme));
    };
    div()
        .flex()
        .flex_col()
        .child(line(
            "Find in Files: ",
            quick.split(),
            fields.field == Field::Text,
            None,
            theme,
        ))
        .child(buttons(fields, theme, cx))
        .child(
            line(
                "in: ",
                split_at(&fields.in_text, fields.in_caret),
                fields.field == Field::In,
                Some("type to narrow the places below"),
                theme,
            )
            .debug_selector(|| "quick-open-in".to_owned()),
        )
        .child(
            line(
                "files: ",
                split_at(&fields.files, fields.files_caret),
                fields.field == Field::Files,
                Some("e.g. *.cs, !*.md, !Tests"),
                theme,
            )
            .debug_selector(|| "quick-open-files".to_owned()),
        )
        .child(
            div()
                .pt(px(2.0))
                .text_color(color(theme.text_dim))
                .child("Tab: next field · Up/Down: place · Enter: search"),
        )
}

/// One field: its title, its text with the caret when keys go to it, and a
/// dim hint while it is empty. Text wider than the box is cut, never drawn
/// outside it, with the caret in sight (BB-BUG-113).
pub(super) fn line(
    title: &str,
    (before, after): (&str, &str),
    active: bool,
    hint: Option<&'static str>,
    theme: Theme,
) -> gpui::Div {
    let empty: bool = before.is_empty() && after.is_empty();
    div()
        .min_w(px(0.0))
        .py(px(2.0))
        .flex()
        .items_center()
        .child(div().flex_none().child(title.to_owned()))
        .child(
            before_caret(
                div()
                    .child(before.to_owned())
                    .debug_selector(move || named(active, "typed")),
            )
            .debug_selector(move || named(active, "before")),
        )
        .when(active, |d: gpui::Div| {
            d.child(
                div()
                    .flex_none()
                    .w(px(2.0))
                    .h(px(16.0))
                    .bg(color(theme.text))
                    .debug_selector(|| "quick-open-caret".to_owned()),
            )
        })
        .child(after_caret(after.to_owned()).debug_selector(move || named(active, "after")))
        .when_some(hint.filter(|_: &&str| empty), |d: gpui::Div, hint: &str| {
            d.child(
                div()
                    .pl(px(8.0))
                    .text_color(color(theme.text_dim))
                    .child(hint),
            )
        })
}

/// The test name of a part of a line: plain only on the field keys go to.
fn named(active: bool, part: &str) -> String {
    format!("quick-open-{}{part}", if active { "" } else { "idle-" })
}

/// Rider's scope buttons, then its toggles; the ones in use are filled.
fn buttons(fields: &FindFields, theme: Theme, cx: &mut Context<ExplorerView>) -> gpui::Div {
    let scopes: [(&'static str, Scope); 3] = [
        ("Solution", Scope::Solution),
        ("Project", Scope::Project),
        ("Directory", Scope::Directory),
    ];
    let toggles: [(&'static str, Toggle, bool); 3] = [
        ("Cc", Toggle::Case, fields.options.case),
        ("W", Toggle::Word, fields.options.word),
        (".*", Toggle::Regex, fields.options.regex),
    ];
    div()
        .py(px(2.0))
        .flex()
        .gap(px(6.0))
        .children(scopes.map(|(name, scope): (&'static str, Scope)| {
            button(name, fields.scope == scope, theme, cx).on_click(cx.listener(
                move |view: &mut ExplorerView,
                      _: &gpui::ClickEvent,
                      _: &mut gpui::Window,
                      cx: &mut Context<ExplorerView>| {
                    if let Some(quick) = view.quick_open.as_mut() {
                        quick.set_scope(scope);
                    }
                    cx.notify();
                },
            ))
        }))
        .child(div().flex_1())
        .children(
            toggles.map(|(name, which, on): (&'static str, Toggle, bool)| {
                button(name, on, theme, cx).on_click(cx.listener(
                    move |view: &mut ExplorerView,
                          _: &gpui::ClickEvent,
                          _: &mut gpui::Window,
                          cx: &mut Context<ExplorerView>| {
                        if let Some(quick) = view.quick_open.as_mut() {
                            quick.toggle(which);
                        }
                        cx.notify();
                    },
                ))
            }),
        )
}

fn button(
    name: &'static str,
    on: bool,
    theme: Theme,
    _: &mut Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(name)
        .debug_selector(move || format!("find-button-{name}"))
        .px(px(6.0))
        .rounded(px(3.0))
        .border_1()
        .border_color(color(if on { theme.accent } else { theme.border }))
        .when(on, |d: gpui::Stateful<gpui::Div>| {
            d.bg(color(theme.surface))
        })
        .cursor_pointer()
        .child(name)
}
