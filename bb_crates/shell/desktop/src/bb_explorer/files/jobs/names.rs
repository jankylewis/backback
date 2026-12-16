//! The Explorer's name search (BB-FEAT-123): Enter or ⌕ searches file and
//! folder names, never typing (headmate 2026-12-16); Esc gives the tree back.

use std::path::PathBuf;

use bb_ui::bb_theme::Theme;
use gpui::{
    div, prelude::*, px, AnyElement, AsyncWindowContext, Context, KeyDownEvent, ScrollStrategy,
    WeakEntity, Window,
};

use crate::{color, ExplorerView};

/// The most names one search shows.
const CAP: usize = 500;

/// The filter row's state.
#[derive(Debug, Default)]
pub(crate) struct NameSearch {
    /// The filter text.
    pub(crate) text: String,
    /// Keys go to the filter.
    pub(crate) typing: bool,
    /// The text searched last; none when the tree is whole.
    searched: Option<String>,
    /// The folders are being read.
    finding: bool,
    /// Counts the searches: an older one's answer is dropped.
    round: u64,
    /// Why the tree shows no row, or only some.
    said: Option<String>,
}

/// Search the names under the root for the filter; an empty filter gives
/// the tree back.
pub(crate) fn search(view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>) {
    let text: String = view.name_search.text.trim().to_owned();
    if text.is_empty() {
        clear(view, cx);
        return;
    }
    let search: &mut NameSearch = &mut view.name_search;
    search.round = search.round.wrapping_add(1);
    search.finding = true;
    search.searched = Some(text.clone());
    search.said = None;
    let round: u64 = search.round;
    let folder: PathBuf = view.tree.search_folder();
    let job: gpui::Task<Vec<PathBuf>> = cx
        .background_executor()
        .spawn(async move { bb_explorer::matching_names(&folder, &text, CAP) });
    cx.spawn_in(
        window,
        async move |view: WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext| {
            let found: Vec<PathBuf> = job.await;
            view.update_in(
                cx,
                |view: &mut ExplorerView, _: &mut Window, cx: &mut Context<ExplorerView>| {
                    show(view, round, &found, cx);
                },
            )
            .ok();
        },
    )
    .detach();
    cx.notify();
}

/// Search `round` read the folders: the tree shows only what it found.
fn show(view: &mut ExplorerView, round: u64, found: &[PathBuf], cx: &mut Context<ExplorerView>) {
    if round != view.name_search.round {
        return;
    }
    view.name_search.finding = false;
    let shown: usize = view.tree.show_only(found);
    let text: String = view.name_search.searched.clone().unwrap_or_default();
    view.name_search.said = if shown == 0 {
        Some(format!("No file or folder name holds \"{text}\""))
    } else if found.len() >= CAP {
        Some(format!("The first {CAP} names that hold \"{text}\""))
    } else {
        None
    };
    view.selected = 0;
    view.explorer_scroll.scroll_to_item(0, ScrollStrategy::Top);
    cx.notify();
}

/// Empty the filter and give the tree back as the user had it.
pub(crate) fn clear(view: &mut ExplorerView, cx: &mut Context<ExplorerView>) {
    let search: &mut NameSearch = &mut view.name_search;
    search.round = search.round.wrapping_add(1);
    search.text.clear();
    search.searched = None;
    search.finding = false;
    search.said = None;
    if view.tree.clear_filter() {
        view.selected = 0;
    }
    cx.notify();
}

/// Filter keys: Enter searches; Esc or Cmd+Backspace clears; a paste searches.
pub(crate) fn key(
    view: &mut ExplorerView,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if !view.name_search.typing {
        // Esc gives the tree back after a search too, not only while typing.
        if event.keystroke.key == "escape" && view.tree.filtered() {
            clear(view, cx);
            cx.stop_propagation();
        }
        return;
    }
    let mods: gpui::Modifiers = event.keystroke.modifiers;
    match event.keystroke.key.as_str() {
        "escape" => {
            view.name_search.typing = false;
            clear(view, cx);
        }
        "enter" => {
            view.name_search.typing = false;
            search(view, window, cx);
        }
        "backspace" if mods.platform => clear(view, cx),
        "backspace" => {
            view.name_search.text.pop();
        }
        "v" if mods.platform => {
            let pasted: Option<String> = cx
                .read_from_clipboard()
                .and_then(|item: gpui::ClipboardItem| item.text())
                .and_then(|text: String| text.lines().next().map(|l: &str| l.trim().to_owned()));
            if let Some(line) = pasted {
                view.name_search.text.push_str(&line);
                search(view, window, cx);
            }
        }
        _ if mods.platform || mods.control => return,
        _ => {
            if let Some(ch) = &event.keystroke.key_char {
                view.name_search.text.push_str(ch);
            }
        }
    }
    cx.stop_propagation();
    cx.notify();
}

/// The filter row: `Filter:`, the text, what Enter would do, and ⌕.
pub(crate) fn row(view: &ExplorerView, cx: &mut Context<ExplorerView>) -> AnyElement {
    let theme: Theme = view.theme;
    let search: &NameSearch = &view.name_search;
    let text: &str = search.text.trim();
    let hint: Option<&'static str> = hint(search);
    let caret: &str = if search.typing { "▌" } else { "" };
    div()
        .id("explorer-filter")
        .debug_selector(|| String::from("explorer-filter"))
        .px_2()
        .min_h(px(28.0))
        .flex()
        .items_center()
        .gap_2()
        .overflow_hidden()
        .bg(color(theme.overlay))
        .text_color(color(theme.text))
        .child(div().flex_none().child("Filter:"))
        .child(
            div()
                .debug_selector(|| String::from("explorer-filter-text"))
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(format!("{}{caret}", search.text)),
        )
        .children(hint.map(|hint: &'static str| {
            div()
                .debug_selector(|| String::from("explorer-filter-hint"))
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(color(theme.text_dim))
                .child(hint)
        }))
        .child(icon(!text.is_empty(), theme, cx))
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             window: &mut Window,
             cx: &mut Context<ExplorerView>| {
                view.name_search.typing = true;
                window.focus(&view.focus, cx);
                cx.notify();
            },
        ))
        .into_any_element()
}

/// What Enter would do, or that the folders are being read.
fn hint(search: &NameSearch) -> Option<&'static str> {
    let text: &str = search.text.trim();
    if search.finding {
        Some("Searching…")
    } else if !text.is_empty() && search.searched.as_deref() != Some(text) {
        Some("Enter: search names")
    } else {
        None
    }
}

/// ⌕: a click searches as Enter does; bright while there is text.
fn icon(ready: bool, theme: Theme, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    div()
        .id("explorer-filter-search")
        .debug_selector(|| String::from("explorer-filter-search"))
        .flex_none()
        .ml_auto()
        .cursor_pointer()
        .text_color(color(if ready { theme.accent } else { theme.text_dim }))
        .child("⌕")
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             window: &mut Window,
             cx: &mut Context<ExplorerView>| {
                cx.stop_propagation();
                view.name_search.typing = false;
                search(view, window, cx);
            },
        ))
}

/// The line under the filter row when the search shows no row, or not all.
pub(crate) fn said(view: &ExplorerView) -> Option<AnyElement> {
    let text: String = view.name_search.said.clone()?;
    Some(
        div()
            .debug_selector(|| String::from("explorer-filter-said"))
            .px_2()
            .min_h(px(24.0))
            .text_color(color(view.theme.text_dim))
            .child(text)
            .into_any_element(),
    )
}
