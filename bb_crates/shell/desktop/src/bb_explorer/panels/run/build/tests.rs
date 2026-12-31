//! BB-FEAT-130: Build Solution in the Explorer's right-click menu, only
//! where there is a solution to build.

use std::path::Path;

use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};

use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig};
use crate::ExplorerView;

/// Open the menu of `path`'s row; where Build Solution is in it, if it is.
fn build_row(rig: &Rig, vcx: &mut VisualTestContext, path: &Path) -> Option<Bounds<Pixels>> {
    rig.view.update(
        vcx,
        |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            crate::files::open_menu(v, path.to_path_buf(), gpui::Point::default());
            cx.notify();
        },
    );
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("file-menu").is_some());
    vcx.debug_bounds("file-menu-build")
}

fn status(rig: &Rig, vcx: &mut VisualTestContext) -> String {
    rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        v.status.clone().unwrap_or_default()
    })
}

#[gpui::test]
fn build_solution_shows_only_where_a_solution_is(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = rig_with(cx, false, true, "class A {}\n");
    let root: &Path = &rig.root;
    assert!(build_row(&rig, vcx, root).is_none(), "no solution here");
    let inner: std::path::PathBuf = root.join("Inner");
    std::fs::create_dir(&inner).unwrap();
    for name in ["Top.sln", "Top.slnx"] {
        let file: std::path::PathBuf = root.join(name);
        std::fs::write(&file, "").unwrap();
        assert!(build_row(&rig, vcx, root).is_some(), "{name}");
        assert!(build_row(&rig, vcx, &file).is_some(), "{name} itself");
        assert!(build_row(&rig, vcx, &inner).is_none(), "not a folder below");
        assert!(build_row(&rig, vcx, &rig.file).is_none(), "not a C# file");
        std::fs::remove_file(&file).unwrap();
    }
}

/// BB-BUG-112: a build that ended with an error said "Build succeeded" when
/// no line of its output named one.
#[test]
fn a_failed_build_never_reads_as_a_success() {
    let shell: &dyn Fn(&str) -> Result<String, String> = &|script: &str| {
        let mut command: std::process::Command = std::process::Command::new("/bin/sh");
        command.args(["-c", script]);
        super::run::wait(super::run::spawn(command, "sh").unwrap())
            .and_then(|done: super::run::Done| super::read(&done, super::issues, Path::new("/s")))
            .map(|found: Vec<super::Issue>| format!("{} issues", found.len()))
    };
    assert_eq!(shell("echo fine").unwrap(), "0 issues");
    assert_eq!(shell("echo why; echo; exit 1").unwrap_err(), "why");
    let named: &str = "echo '/s/a.csproj : error NU1301: no'; exit 1";
    assert_eq!(shell(named).unwrap(), "1 issues");
}

/// The picked folder's own solution builds, not the workspace's.
#[gpui::test]
fn a_click_builds_that_solution_unless_no_write(cx: &mut TestAppContext) {
    for no_write in [true, false] {
        let (rig, vcx): (Rig, &mut VisualTestContext) =
            rig_with(cx, no_write, true, "class A {}\n");
        let inner: std::path::PathBuf = rig.root.join("Inner");
        std::fs::create_dir(&inner).unwrap();
        std::fs::write(rig.root.join("Top.slnx"), "not a solution").unwrap();
        std::fs::write(inner.join("Inner.slnx"), "<Solution />").unwrap();
        let row: Bounds<Pixels> = build_row(&rig, vcx, &inner).unwrap();
        vcx.simulate_click(row.center(), gpui::Modifiers::default());
        let said: String = status(&rig, vcx);
        assert!(vcx.debug_bounds("file-menu").is_none(), "the menu closes");
        if no_write {
            assert!(said.contains("--no-write"), "{said}");
            continue;
        }
        let started: std::time::Instant = std::time::Instant::now();
        let mut last: String = said.clone();
        while last.starts_with("Building") && started.elapsed().as_secs() < 60 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            vcx.run_until_parked();
            last = status(&rig, vcx);
        }
        assert!(last.starts_with("Build succeeded"), "{said} / {last}");
    }
}
