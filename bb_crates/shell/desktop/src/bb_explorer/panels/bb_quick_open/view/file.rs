use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use super::super::QuickOpen;
use crate::{color, ExplorerView};

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct FindInFile;

pub(crate) fn open(
    view: &mut ExplorerView,
    _: &FindInFile,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let Some(path): Option<std::path::PathBuf> = view
        .tabs
        .active_tab()
        .map(|tab: &crate::editor::Tab| tab.path.clone())
    else {
        return;
    };
    view.quick_open = Some(QuickOpen::file_box(path));
    window.focus(&view.quick_focus, cx);
    cx.notify();
}

pub(super) fn key(
    view: &mut ExplorerView,
    event: &gpui::KeyDownEvent,
    cx: &mut Context<ExplorerView>,
) -> bool {
    let Some(quick): Option<&mut QuickOpen> = view
        .quick_open
        .as_mut()
        .filter(|quick: &&mut QuickOpen| quick.file_find().is_some())
    else {
        return false;
    };
    if event.keystroke.key == "escape" {
        return false;
    }
    if event.keystroke.key == "enter" {
        step(view, !event.keystroke.modifiers.shift, cx);
        return true;
    }
    let before: String = quick.query.clone();
    let paste: Option<String> = (event.keystroke.key == "v" && event.keystroke.modifiers.platform)
        .then(|| cx.read_from_clipboard())
        .flatten()
        .and_then(|item: gpui::ClipboardItem| item.text());
    quick.press(&event.keystroke, paste);
    if before != quick.query {
        refresh(view, cx);
    }
    cx.notify();
    true
}

pub(super) fn refresh(view: &mut ExplorerView, cx: &mut Context<ExplorerView>) {
    let Some(quick): Option<&QuickOpen> = view.quick_open.as_ref() else {
        return;
    };
    let Some(find): Option<&super::super::bb_model::FileFind> = quick.file_find() else {
        return;
    };
    let path: std::path::PathBuf = find.path.clone();
    let query: String = quick.query.clone();
    let Some(tab): Option<&crate::editor::Tab> = view
        .tabs
        .active_tab()
        .filter(|tab: &&crate::editor::Tab| tab.path == path)
    else {
        return;
    };
    if let Some(find) = view.quick_open.as_mut().and_then(QuickOpen::file_find_mut) {
        find.refresh(&query, &tab.document);
    }
    select(view);
    cx.notify();
}

pub(super) fn step(view: &mut ExplorerView, next: bool, cx: &mut Context<ExplorerView>) {
    if let Some(find) = view.quick_open.as_mut().and_then(QuickOpen::file_find_mut) {
        find.step(next);
    }
    select(view);
    cx.notify();
}

fn select(view: &mut ExplorerView) {
    let Some(find): Option<&super::super::bb_model::FileFind> =
        view.quick_open.as_ref().and_then(QuickOpen::file_find)
    else {
        return;
    };
    let Some((start, end)): Option<(bb_text::CharIdx, bb_text::CharIdx)> = find.current() else {
        return;
    };
    let path: std::path::PathBuf = find.path.clone();
    let Some(tab): Option<&mut crate::editor::Tab> = view.tabs.tab_mut(&path) else {
        return;
    };
    if tab.document.select(start, end).is_ok() {
        let line: usize = tab.document.cursor_line();
        crate::editor::wrap::reveal(&view.tabs, line, gpui::ScrollStrategy::Center);
    }
}

pub(super) fn button(
    id: &'static str,
    label: &'static str,
    next: bool,
    theme: bb_ui::bb_theme::Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .px(px(6.0))
        .mr_1()
        .border_1()
        .border_color(color(theme.border))
        .rounded(px(3.0))
        .cursor_pointer()
        .child(label)
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                step(view, next, cx);
            },
        ))
}

pub(super) fn query_line(
    quick: &QuickOpen,
    theme: bb_ui::bb_theme::Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    let (before, after): (&str, &str) = quick.split();
    let (current, total): (usize, usize) = quick
        .file_find()
        .map_or((0, 0), |find: &super::super::bb_model::FileFind| {
            find.count()
        });
    div()
        .flex()
        .items_center()
        .child(super::bb_lines::line("Find: ", (before, after), true, None, theme).flex_1())
        .child(
            div()
                .debug_selector(move || format!("file-find-count-{current}-of-{total}"))
                .mr_2()
                .child(format!("{current}/{total}")),
        )
        .child(button("file-find-previous", "Previous", false, theme, cx))
        .child(button("file-find-next", "Next", true, theme, cx))
}
