//! Tests panel steps: the handlers a row click, its ▶ and its ■ run.

use std::path::PathBuf;

use bb_testkit::Fqn;
use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::ExplorerView;

/// The first listed spec whose name holds `name`, with its project.
fn find(view: &ExplorerView, name: &str) -> Option<(PathBuf, Fqn)> {
    view.tests.model.projects().iter().find_map(
        |(path, project): (&PathBuf, &crate::tests_panel::model::ProjectTests)| {
            project
                .specs
                .keys()
                .find(|fqn: &&Fqn| fqn.as_str().contains(name))
                .map(|fqn: &Fqn| (path.clone(), fqn.clone()))
        },
    )
}

pub(super) fn open(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, name: &str) {
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| match find(
            v, name,
        ) {
            Some((path, fqn)) => crate::tests_panel::open_spec(v, &path, &fqn, window, cx),
            None => eprintln!("bb_script no spec named {name}"),
        },
    );
}

pub(super) fn run(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, name: &str) {
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| match find(
            v, name,
        ) {
            Some((path, fqn)) => crate::tests_panel::run_spec(v, path, fqn, window, cx),
            None => eprintln!("bb_script no spec named {name}"),
        },
    );
}

pub(super) fn stop(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext) {
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, _: &mut Window, cx: &mut Context<ExplorerView>| {
            crate::tests_panel::stop(v, cx);
        },
    );
}

/// The Build of the project named `name` (its file stem), as its row's Build
/// (BB-FEAT-124 readback).
pub(super) fn build(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, name: &str) {
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| {
            let found: Option<PathBuf> = v
                .tests
                .model
                .projects()
                .keys()
                .find(|path: &&PathBuf| {
                    path.file_stem()
                        .is_some_and(|stem: &std::ffi::OsStr| stem == name)
                })
                .cloned();
            match found {
                Some(path) => crate::tests_panel::rebuild(v, path, window, cx),
                None => eprintln!("bb_script no project named {name}"),
            }
        },
    );
}

/// Pick the open menu's code item `key` (BB-FEAT-125 readback), as its click.
pub(super) fn menu_pick(view: &WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext, key: &str) {
    let _gone: gpui::Result<()> = view.update_in(
        cx,
        |v: &mut ExplorerView, _: &mut Window, cx: &mut Context<ExplorerView>| {
            let pick: Option<crate::editor::code_menu::CodePick> = crate::editor::code_menu::PICKS
                .into_iter()
                .find(|p: &crate::editor::code_menu::CodePick| p.key() == key);
            match (v.tests.menu.take(), pick) {
                (Some(_), Some(pick)) => pick.act(v),
                (None, _) => eprintln!("bb_script no menu open"),
                (Some(_), None) => eprintln!("bb_script no menu item {key}"),
            }
            cx.notify();
        },
    );
}

/// `drag:<x>,<y>:<x>,<y>`: the left button goes down at the first window
/// point, moves to the second and comes up there (BB-FEAT-128 readback).
pub(super) fn drag(cx: &mut AsyncWindowContext, from: &str, to: &str) {
    use gpui::{Modifiers, MouseButton, Pixels, PlatformInput, Point};
    let (from, to): (Point<Pixels>, Point<Pixels>) = (point(from), point(to));
    let (button, modifiers): (MouseButton, Modifiers) = (MouseButton::Left, Modifiers::default());
    let events: [PlatformInput; 3] = [
        PlatformInput::MouseDown(gpui::MouseDownEvent {
            button,
            position: from,
            modifiers,
            click_count: 1,
            first_mouse: false,
        }),
        PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: to,
            pressed_button: Some(button),
            modifiers,
        }),
        PlatformInput::MouseUp(gpui::MouseUpEvent {
            button,
            position: to,
            modifiers,
            click_count: 1,
        }),
    ];
    let _gone: gpui::Result<()> = cx.update(|window: &mut Window, cx: &mut gpui::App| {
        for event in events {
            window.dispatch_event(event, cx);
        }
    });
}

/// `<x>,<y>` as a window point.
fn point(text: &str) -> gpui::Point<gpui::Pixels> {
    let (x, y): (&str, &str) = text.split_once(',').unwrap_or_default();
    gpui::point(gpui::px(super::pixels(x)), gpui::px(super::pixels(y)))
}
