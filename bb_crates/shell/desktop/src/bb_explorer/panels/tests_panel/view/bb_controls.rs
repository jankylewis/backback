use super::super::Input;
use crate::quick_open::{draw, Names, TextLine};
use crate::{color, ExplorerView};
use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, Context, IntoElement, KeyDownEvent, Window};

/// The filter's text box.
pub(super) fn filter_query(view: &ExplorerView, cx: &Context<ExplorerView>) -> impl IntoElement {
    let names: Names = Names {
        text: "test-filter-text",
        caret: "test-filter-caret",
        hint: "",
    };
    let active: bool = view.tests.input == Input::Filter;
    draw(
        &view.tests.filter,
        names,
        active,
        pick_filter,
        (view.theme, cx),
    )
}

/// The category's text box.
pub(super) fn category_query(view: &ExplorerView, cx: &Context<ExplorerView>) -> impl IntoElement {
    let names: Names = Names {
        text: "test-category-text",
        caret: "test-category-caret",
        hint: "",
    };
    let active: bool = view.tests.input == Input::Category;
    draw(
        &view.tests.category,
        names,
        active,
        pick_category,
        (view.theme, cx),
    )
}

fn pick_filter(view: &mut ExplorerView) -> Option<&mut TextLine> {
    if view.tests.side != crate::tests_panel::Side::Tests {
        return None;
    }
    view.tests.input = Input::Filter;
    Some(&mut view.tests.filter)
}

fn pick_category(view: &mut ExplorerView) -> Option<&mut TextLine> {
    if view.tests.side != crate::tests_panel::Side::Tests {
        return None;
    }
    view.tests.input = Input::Category;
    Some(&mut view.tests.category)
}

/// The filter's search icon: a click searches every project, as Enter does
/// (BB-BUG-104). Bright while the filter holds a word to search.
pub(super) fn search_icon(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    let ready: bool = super::super::find::word(view.tests.filter.trim()).is_some();
    div()
        .id("test-filter-search")
        .debug_selector(|| String::from("test-filter-search"))
        .flex_none()
        .cursor_pointer()
        .text_color(color(if ready { theme.accent } else { theme.text_dim }))
        .child("⌕")
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             window: &mut Window,
             cx: &mut Context<ExplorerView>| {
                cx.stop_propagation();
                view.tests.input = super::super::Input::None;
                super::super::find::search(view, window, cx);
                cx.notify();
            },
        ))
}

/// Keys of the filter and the category boxes. In the filter, Enter and a
/// paste also search the projects not listed yet.
pub(super) fn filter_key(
    view: &mut ExplorerView,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let category: bool = view.tests.input == super::super::Input::Category;
    if view.tests.input == super::super::Input::None {
        return;
    }
    let pasted: Option<String> = pasted(event, cx);
    let text: &mut TextLine = if category {
        &mut view.tests.category
    } else {
        &mut view.tests.filter
    };
    let mut find: bool = false;
    match event.keystroke.key.as_str() {
        "escape" => {
            view.tests.input = super::super::Input::None;
        }
        "enter" => {
            view.tests.input = super::super::Input::None;
            find = !category;
            if category {
                super::super::run_category(view, window, cx);
            }
        }
        _ => {
            if let Some(line) = &pasted {
                text.insert(line);
                find = !category;
            } else {
                text.press(&event.keystroke, cx);
            }
        }
    }
    cx.stop_propagation();
    if find {
        super::super::find::search(view, window, cx);
    }
    cx.notify();
}

/// Cmd+V: the clipboard's first line, trimmed (a test's name copied in the
/// editor may bring spaces or a line break).
fn pasted(event: &KeyDownEvent, cx: &mut Context<ExplorerView>) -> Option<String> {
    let paste: bool = event.keystroke.key == "v" && event.keystroke.modifiers.platform;
    let text: String = paste.then(|| cx.read_from_clipboard()).flatten()?.text()?;
    text.lines().next().map(|line: &str| line.trim().to_owned())
}

/// EXPLORER and TESTS side by side, as the headmate asked (2026-11-03): the
/// chosen one in pink, the other one a link to its panel; one turned off in
/// Settings has no tab.
pub(crate) fn side_tabs(
    side: crate::tests_panel::Side,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    use crate::tests_panel::Side;
    let shown: bb_ui::Shown = crate::settings::typography(cx).shown;
    let files: Option<gpui::Stateful<gpui::Div>> = shown.explorer.then(|| {
        tab(
            ("open-files", "EXPLORER"),
            side == Side::Files,
            theme,
            cx,
            |view: &mut ExplorerView, _: &mut Window, cx: &mut Context<ExplorerView>| {
                view.tests.side = Side::Files;
                cx.notify();
            },
        )
    });
    let tests: Option<gpui::Stateful<gpui::Div>> = shown.tests.then(|| {
        tab(
            ("open-tests", "TESTS"),
            side == Side::Tests,
            theme,
            cx,
            crate::tests_panel::open,
        )
    });
    div().flex().gap_4().children(files).children(tests)
}

/// One tab: a click on the other tab switches the panel; on the chosen one
/// it does nothing.
fn tab(
    (id, label): (&'static str, &'static str),
    chosen: bool,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
    switch: impl Fn(&mut ExplorerView, &mut Window, &mut Context<ExplorerView>) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || String::from(id))
        .cursor_pointer()
        .text_color(color(tab_color(chosen, theme)))
        .child(label)
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                cx.stop_propagation();
                if !chosen {
                    switch(view, window, cx);
                }
            },
        ))
}

/// Pink for the chosen tab, the text colour for the other one.
fn tab_color(chosen: bool, theme: Theme) -> bb_ui::bb_theme::Rgb {
    if chosen {
        theme.chosen
    } else {
        theme.text
    }
}

#[cfg(test)]
mod tests {
    use super::tab_color;

    #[test]
    fn the_chosen_tab_is_pink_and_the_other_one_takes_the_text_colour() {
        let theme: bb_ui::bb_theme::Theme = bb_ui::bb_theme::LIGHT;
        assert_eq!(tab_color(true, theme), theme.chosen);
        assert_eq!(tab_color(false, theme), theme.text);
    }
}
