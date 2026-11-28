//! Start a real `backback`, wait for the processes a scenario needs, end
//! it, and list what is left (BBEOD42).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use super::bb_tree::{fixture, launch, shown, tree, wanted, App, Row};
use super::hang;

const SERVERS_UP: Duration = Duration::from_secs(240);
const LEFT_AFTER: Duration = Duration::from_secs(5);
const SERVER_LOGS: [&str; 3] = [
    "backback-roslyn.log",
    "backback-rust-analyzer.log",
    "backback-pyright.log",
];

fn setup_failed(lines: &[String]) -> bool {
    lines
        .iter()
        .any(|line: &String| line == "bb_wait failed" || line == "bb_wait timeout")
}

#[test]
fn a_reported_server_failure_ends_setup_without_waiting_for_its_process() {
    let lines: Vec<String> = vec![String::from("bb_wait timeout")];
    assert!(setup_failed(&lines));
    assert!(setup_failed(&[String::from("bb_wait failed")]));
    assert!(!setup_failed(&[String::from("bb_wait_ms=1200")]));
}

fn server_logs(pid: u32, base: &Path) -> Vec<String> {
    let prefix: String = format!("backback-intel-{pid}-");
    let Ok(entries): std::io::Result<std::fs::ReadDir> = std::fs::read_dir(base) else {
        return vec![String::from("server log directory unavailable")];
    };
    let found: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry: &std::fs::DirEntry| {
            entry.file_name().to_string_lossy().starts_with(&prefix)
        })
        .flat_map(|entry: std::fs::DirEntry| {
            let root: PathBuf = entry.path();
            ["", "log"].into_iter().flat_map(move |folder: &str| {
                let log_dir: PathBuf = root.join(folder);
                SERVER_LOGS
                    .into_iter()
                    .filter_map(move |name: &str| captured_log(&log_dir.join(name)))
            })
        })
        .collect();
    if found.is_empty() {
        vec![String::from("server logs not found")]
    } else {
        found
    }
}

fn captured_log(path: &Path) -> Option<String> {
    match std::fs::read_to_string(path) {
        Ok(content) => {
            let tail: String = content
                .chars()
                .rev()
                .take(16_000)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            Some(format!("{}: {tail}", path.display()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => Some(format!("{}: unavailable ({error})", path.display())),
    }
}

#[test]
fn setup_evidence_reads_the_owned_server_logs_before_cleanup() {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let log: PathBuf = dir
        .path()
        .join("backback-intel-42-0/log/backback-roslyn.log");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(&log, "MEF cache write failed").unwrap();
    let rust_log: PathBuf = dir
        .path()
        .join("backback-intel-42-1/backback-rust-analyzer.log");
    std::fs::create_dir_all(rust_log.parent().unwrap()).unwrap();
    std::fs::write(rust_log, "analyzer stopped").unwrap();
    let python_log: PathBuf = dir.path().join("backback-intel-42-2/backback-pyright.log");
    std::fs::create_dir_all(python_log.parent().unwrap()).unwrap();
    std::fs::write(python_log, "pyright stopped").unwrap();
    let logs: Vec<String> = server_logs(42, dir.path());
    assert!(logs
        .iter()
        .any(|line: &String| line.contains("MEF cache write failed")));
    assert!(logs
        .iter()
        .any(|line: &String| line.contains("analyzer stopped")));
    assert!(logs
        .iter()
        .any(|line: &String| line.contains("pyright stopped")));
}

pub struct Running {
    pub app: App,
    pub pid: u32,
    seen: BTreeMap<u32, Row>,
    _dir: tempfile::TempDir,
}

pub fn running(keys: &str, quit: bool, mark: &str) -> Running {
    running_with(keys, quit, mark, &[])
}

pub fn running_with(keys: &str, quit: bool, mark: &str, also: &[&'static str]) -> Running {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let (file, _root, state): (PathBuf, PathBuf, PathBuf) = fixture(dir.path());
    let mut servers: Vec<&str> = wanted();
    servers.extend_from_slice(also);
    up(dir, (&file, &state), (keys, quit, mark), &servers)
}

fn up(
    dir: tempfile::TempDir,
    (file, state): (&Path, &Path),
    (keys, quit, mark): (&str, bool, &str),
    servers: &[&str],
) -> Running {
    let mut app: App = launch(file, state, keys, quit);
    let pid: u32 = app.child.id();
    let mut seen: BTreeMap<u32, Row> = BTreeMap::new();
    let started: Instant = Instant::now();
    let mut marked: bool = false;
    let mut marked_at: Option<Instant> = None;
    while started.elapsed() < SERVERS_UP {
        seen.extend(tree(pid, &seen));
        marked = marked || app.printed(mark, Duration::ZERO);
        if marked && marked_at.is_none() {
            marked_at = Some(Instant::now());
        }
        let all_up: bool = servers
            .iter()
            .all(|name: &&str| seen.values().any(|row: &Row| row.command.contains(name)));
        if all_up && marked {
            break;
        }
        if setup_failed(&app.said.lock().unwrap())
            || marked_at.is_some_and(|at: Instant| at.elapsed() >= Duration::from_secs(120))
        {
            break;
        }
        if app.child.try_wait().unwrap().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    verify_up(&mut app, &seen, servers, mark, marked);
    Running {
        app,
        pid,
        seen,
        _dir: dir,
    }
}

fn verify_up(app: &mut App, seen: &BTreeMap<u32, Row>, servers: &[&str], mark: &str, marked: bool) {
    let pid: u32 = app.child.id();
    let missing: Vec<&&str> = servers
        .iter()
        .filter(|name: &&&str| !seen.values().any(|row: &Row| row.command.contains(**name)))
        .collect();
    let current: BTreeMap<u32, Row> = tree(pid, seen);
    assert!(
        missing.is_empty() && marked && !setup_failed(&app.said.lock().unwrap()),
        "servers missing {missing:?}, mark {mark} printed {marked}, backback ended {}; said {:?}; process tree {:?}; server logs {:?}",
        app.child.try_wait().unwrap().is_some(),
        app.said.lock().unwrap(),
        shown(&current),
        server_logs(pid, &std::env::temp_dir()),
    );
}

pub fn nothing_left(mut run: Running, how: &str) {
    if run.app.child.try_wait().unwrap().is_none() {
        let _ended: bool = run.app.ended_within(Duration::from_secs(30));
    }
    let _reaped: std::io::Result<std::process::ExitStatus> = run.app.child.wait();
    let before: Vec<String> = shown(&run.seen);
    let started: Instant = Instant::now();
    let mut left: BTreeMap<u32, Row> = tree(run.pid, &run.seen);
    while !left.is_empty() && started.elapsed() < LEFT_AFTER {
        std::thread::sleep(Duration::from_millis(200));
        run.seen.extend(left);
        left = tree(run.pid, &run.seen);
    }
    eprintln!(
        "{how}: before {before:#?}\n{how}: left after {LEFT_AFTER:?}: {:#?}",
        shown(&left)
    );
    let pids: Vec<String> = left.keys().map(u32::to_string).collect();
    if !pids.is_empty() {
        let _cleanup: std::io::Result<std::process::ExitStatus> =
            Command::new("/bin/kill").arg("-KILL").args(&pids).status();
    }
    assert!(left.is_empty(), "{how} left {:#?}", shown(&left));
}

pub fn building(keys: &str, mark: &str) -> Running {
    building_on(keys, mark, false)
}

pub fn building_on(keys: &str, mark: &str, slow: bool) -> Running {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let (file, state): (PathBuf, PathBuf) = hang::fixture(dir.path(), slow);
    up(dir, (&file, &state), (keys, false, mark), &[hang::STEP])
}
