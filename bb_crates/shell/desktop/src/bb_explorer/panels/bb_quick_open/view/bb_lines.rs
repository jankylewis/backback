//! The box's typed lines: the query, and Find in Files' "in" and "files"
//! fields. Only the field keys go to draws the caret (BB-BUG-057). Find in
//! Files also shows Rider's scope buttons and its Cc, W and .* toggles.

use gpui::{div, prelude::*, px};

use gpui::Context;

use super::super::bb_model::{draw, Field, FindFields, Names, Pick, Scope, TextLine, Toggle};
use super::super::QuickOpen;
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
        return line(&title, quick, Field::Text, (theme, cx));
    };
    div()
        .flex()
        .flex_col()
        .child(line("Find in Files: ", quick, Field::Text, (theme, cx)))
        .child(buttons(fields, theme, cx))
        .child(line("in: ", quick, Field::In, (theme, cx)))
        .child(line("files: ", quick, Field::Files, (theme, cx)))
        .child(
            div()
                .pt(px(2.0))
                .text_color(color(theme.text_dim))
                .child("Tab: next field · Up/Down: place · Enter: search"),
        )
}

/// One field: its title and its text box (BB-BUG-118).
pub(super) fn line(
    title: &str,
    quick: &QuickOpen,
    field: Field,
    (theme, cx): (Theme, &Context<ExplorerView>),
) -> gpui::Div {
    let fields: Option<&FindFields> = quick.fields();
    let active: bool = fields.is_none_or(|f: &FindFields| f.field == field);
    let (text, hint, pick): (&TextLine, &'static str, Pick) = match (field, fields) {
        (Field::In, Some(f)) => (&f.in_text, "type to narrow the places below", pick_in),
        (Field::Files, Some(f)) => (&f.files, "e.g. *.cs, !*.md, !Tests", pick_files),
        _ => (&quick.query, "", pick_text),
    };
    let names: Names = Names {
        text: match field {
            Field::Text => "quick-open-text",
            Field::In => "quick-open-in",
            Field::Files => "quick-open-files",
        },
        caret: "quick-open-caret",
        hint,
    };
    div()
        .min_w(px(0.0))
        .py(px(2.0))
        .flex()
        .items_center()
        .child(div().flex_none().child(title.to_owned()))
        .child(draw(text, names, active, pick, (theme, cx)))
}

fn pick_text(view: &mut ExplorerView) -> Option<&mut TextLine> {
    Some(view.quick_open.as_mut()?.pick(Field::Text))
}

fn pick_in(view: &mut ExplorerView) -> Option<&mut TextLine> {
    Some(view.quick_open.as_mut()?.pick(Field::In))
}

fn pick_files(view: &mut ExplorerView) -> Option<&mut TextLine> {
    Some(view.quick_open.as_mut()?.pick(Field::Files))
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
