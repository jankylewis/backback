//! The Settings window (Cmd+,): theme, font family, size, tool window side,
//! word wrap, what shows and Reset. Every change applies live to every window and is saved.

use bb_ui::{ThemeId, Typography};
use gpui::{
    div, prelude::*, px, App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions,
};

use crate::color;

#[path = "bb_shown.rs"]
mod shown;

/// Monospace families offered when installed; Menlo is always there.
const CANDIDATES: [&str; 8] = [
    "Menlo",
    "SF Mono",
    "Monaco",
    "JetBrains Mono",
    "Fira Code",
    "Cascadia Code",
    "Source Code Pro",
    "Courier New",
];

pub(crate) struct SettingsWindow {
    families: Vec<SharedString>,
}

impl SettingsWindow {
    #[cfg(test)]
    pub(crate) fn with_families(families: Vec<SharedString>) -> Self {
        Self { families }
    }
}

pub(crate) fn open(cx: &mut App) {
    let installed: Vec<String> = cx.text_system().all_font_names();
    let families: Vec<SharedString> = CANDIDATES
        .iter()
        .filter(|name: &&&str| **name == "Menlo" || installed.iter().any(|f: &String| f == **name))
        .map(|name: &&str| SharedString::from(*name))
        .collect();
    let bounds: Bounds<gpui::Pixels> = Bounds::centered(None, fitted(cx), cx);
    let opened: gpui::Result<gpui::WindowHandle<SettingsWindow>> = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_: &mut Window, cx: &mut App| {
            cx.new(|_: &mut Context<SettingsWindow>| SettingsWindow { families })
        },
    );
    if let Err(error) = opened {
        eprintln!("backback: cannot open Settings: {error}");
    }
}

/// The window's size: its rows grow with the font and the gaps between them
/// do not, so every row shows (BB-FEAT-128); never larger than the display.
fn fitted(cx: &App) -> gpui::Size<gpui::Pixels> {
    let scale: f32 = super::typography(cx).size() / bb_ui::DEFAULT_SIZE;
    let wanted: gpui::Size<gpui::Pixels> = gpui::size(px(480.0 * scale), px(320.0 + 440.0 * scale));
    cx.primary_display()
        .map_or(wanted, |display: std::rc::Rc<dyn gpui::PlatformDisplay>| {
            let under_the_menus: gpui::Size<gpui::Pixels> = gpui::size(px(0.0), px(100.0));
            wanted.min(&(display.bounds().size - under_the_menus))
        })
}

fn button(
    id: SharedString,
    label: SharedString,
    on: bool,
    theme: bb_ui::Theme,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .px(px(10.0))
        .py(px(3.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(color(if on { theme.accent } else { theme.border }))
        .cursor_pointer()
        .child(label)
}

fn heading(text: &'static str, theme: bb_ui::Theme) -> gpui::Div {
    div()
        .pt(px(8.0))
        .text_color(color(theme.text_dim))
        .child(text)
}

type Click = fn(&gpui::ClickEvent, &mut Window, &mut App);

fn change(cx: &mut App, edit: impl FnOnce(&mut Typography)) {
    crate::settings::update_with(cx, edit);
}

fn fonts_row(families: &[SharedString], fonts: &Typography, theme: bb_ui::Theme) -> gpui::Div {
    let buttons: Vec<gpui::Stateful<gpui::Div>> = families
        .iter()
        .map(|family: &SharedString| {
            let chosen: SharedString = family.clone();
            let on: bool = fonts.family == family.as_ref();
            button(format!("font-{family}").into(), family.clone(), on, theme).on_click(
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    let name: String = chosen.to_string();
                    change(cx, move |t: &mut Typography| t.family = name);
                },
            )
        })
        .collect();
    div().flex().flex_wrap().gap(px(6.0)).children(buttons)
}

/// Follow macOS, or one of the themes, each with a swatch of its colours.
fn themes_row(fonts: &Typography, theme: bb_ui::Theme) -> gpui::Div {
    let system: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        super::pick_theme(cx, None);
    };
    let follow: gpui::Stateful<gpui::Div> = button(
        "theme-system".into(),
        "Follow macOS".into(),
        fonts.theme.is_none(),
        theme,
    )
    .on_click(system);
    let picks: Vec<gpui::Stateful<gpui::Div>> = ThemeId::ALL
        .into_iter()
        .map(|id: ThemeId| {
            let look: bb_ui::Theme = id.theme();
            let swatch: gpui::Div = div()
                .size(px(12.0))
                .rounded(px(3.0))
                .border_2()
                .border_color(color(look.accent))
                .bg(color(look.bg));
            let id_text: SharedString = format!("theme-{}", id.key()).into();
            button(id_text, look.name.into(), fonts.theme == Some(id), theme)
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(swatch)
                .on_click(move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    super::pick_theme(cx, Some(id));
                })
        })
        .collect();
    div()
        .flex()
        .flex_wrap()
        .gap(px(6.0))
        .child(follow)
        .children(picks)
}

fn size_row(fonts: &Typography, theme: bb_ui::Theme) -> gpui::Div {
    let down: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        change(cx, |t: &mut Typography| t.step_base(false));
    };
    let up: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        change(cx, |t: &mut Typography| t.step_base(true));
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(button("size-down".into(), "-".into(), false, theme).on_click(down))
        .child(
            div()
                .debug_selector(|| "size-value".to_owned())
                .child(format!("{}", fonts.base)),
        )
        .child(button("size-up".into(), "+".into(), false, theme).on_click(up))
}

fn side_row(fonts: &Typography, theme: bb_ui::Theme) -> gpui::Div {
    let left: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        change(cx, |t: &mut Typography| t.panel_right = false);
    };
    let right: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        change(cx, |t: &mut Typography| t.panel_right = true);
    };
    div()
        .flex()
        .gap(px(6.0))
        .child(button("side-left".into(), "Left".into(), !fonts.panel_right, theme).on_click(left))
        .child(
            button(
                "side-right".into(),
                "Right".into(),
                fonts.panel_right,
                theme,
            )
            .on_click(right),
        )
}

/// Word wrap: Off (the default) or On, as Zed's soft wrap.
fn wrap_row(fonts: &Typography, theme: bb_ui::Theme) -> gpui::Div {
    let off: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        change(cx, |t: &mut Typography| t.wrap = false);
    };
    let on: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
        change(cx, |t: &mut Typography| t.wrap = true);
    };
    div()
        .flex()
        .gap(px(6.0))
        .child(button("wrap-off".into(), "Off".into(), !fonts.wrap, theme).on_click(off))
        .child(button("wrap-on".into(), "On".into(), fonts.wrap, theme).on_click(on))
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme: bb_ui::Theme = crate::theme::current(window, cx);
        let fonts: Typography = super::typography(cx);
        let reset: Click = |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            change(cx, |t: &mut Typography| *t = Typography::default());
        };
        super::root(cx)
            .id("settings")
            .size_full()
            .overflow_y_scroll()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .bg(color(theme.bg))
            .text_color(color(theme.text))
            .child(heading("Theme", theme))
            .child(themes_row(&fonts, theme))
            .child(heading("Font", theme))
            .child(fonts_row(&self.families, &fonts, theme))
            .child(heading("Size", theme))
            .child(size_row(&fonts, theme))
            .child(heading("Tool window", theme))
            .child(side_row(&fonts, theme))
            .child(heading("Word wrap", theme))
            .child(wrap_row(&fonts, theme))
            .child(heading("Show", theme))
            .child(shown::rows(&fonts, theme))
            .child(div().pt(px(12.0)).child(
                button("reset".into(), "Reset to default".into(), false, theme).on_click(reset),
            ))
    }
}
