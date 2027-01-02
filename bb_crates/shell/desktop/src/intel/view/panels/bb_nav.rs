use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::intel::bb_worker::protocol::Place;
use crate::intel::glue::jump;
use crate::intel::model::popups::Front;
use crate::{color, ExplorerView};

pub(super) fn title_bar(
    view: &ExplorerView,
    title: String,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    super::super::one_line(super::super::TITLE_PX)
        .px_2()
        .text_color(color(theme.text_dim))
        .child(
            div()
                .debug_selector(|| "intel-title".to_owned())
                .flex_1()
                .overflow_hidden()
                .text_ellipsis()
                .child(title),
        )
        .when_some(
            view.intel.references.as_ref(),
            |bar: gpui::Div, panel: &crate::intel::model::popups::PlacesPanel| {
                let total: usize = panel.places.len();
                let current: usize = if total == 0 {
                    0
                } else {
                    panel.pick.selected + 1
                };
                bar.child(
                    div()
                        .debug_selector(move || format!("find-count-{current}-of-{total}"))
                        .mr_2()
                        .child(format!("{current}/{total}")),
                )
                .child(nav_button("find-previous", "Previous", false, theme, cx))
                .child(nav_button("find-next", "Next", true, theme, cx))
            },
        )
        .when(crate::run::bb_debug::view::shows(view), |bar: gpui::Div| {
            bar.child(switch("show-debug", "Debug", theme, cx))
        })
        .child(super::super::close_x(
            "intel-panel-close",
            theme,
            cx,
            super::close,
        ))
}

/// The button that changes the pane between Debug and the results under it.
pub(crate) fn switch(
    id: &'static str,
    label: &'static str,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .flex_none()
        .px_2()
        .mr_1()
        .rounded(px(3.0))
        .border_1()
        .border_color(color(theme.border))
        .text_color(color(theme.accent))
        .cursor_pointer()
        .child(label)
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &ClickEvent,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                view.intel.front = match view.intel.front {
                    Front::Debug if view.intel.references.is_some() => Front::Places,
                    Front::Debug => Front::Problems,
                    Front::Places | Front::Problems => Front::Debug,
                };
                cx.notify();
            },
        ))
}

pub(super) fn nav_button(
    id: &'static str,
    label: &'static str,
    next: bool,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .px_2()
        .mr_1()
        .rounded(px(3.0))
        .border_1()
        .border_color(color(theme.border))
        .cursor_pointer()
        .child(label)
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                let Some(panel): Option<&mut crate::intel::model::popups::PlacesPanel> =
                    view.intel.references.as_mut()
                else {
                    return;
                };
                let total: usize = panel.places.len();
                if total == 0 {
                    return;
                }
                panel.pick.selected = if next {
                    (panel.pick.selected + 1) % total
                } else {
                    (panel.pick.selected + total - 1) % total
                };
                let Some(place): Option<Place> = panel.places.get(panel.pick.selected).cloned()
                else {
                    return;
                };
                jump(view, &place, window, cx);
                cx.notify();
            },
        ))
}
