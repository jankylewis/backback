use super::*;

#[tokio::test]
async fn cancelling_a_run_reaps_its_descendant() {
    let file: PathBuf =
        std::env::temp_dir().join(format!("bb-cancel-descendant-{}.txt", std::process::id()));
    let mut call: Call = Call::new("sh", &std::env::temp_dir())
        .args(["-c", "sleep 30 & echo $! > \"$BB_PID_FILE\"; wait"]);
    call.env
        .push(("BB_PID_FILE".into(), file.display().to_string()));
    let task: tokio::task::JoinHandle<Result<Finished, TestkitError>> =
        tokio::spawn(async move { call.finish(Duration::from_secs(30)).await });
    let started: std::time::Instant = std::time::Instant::now();
    while !file.exists() && started.elapsed() < Duration::from_secs(2) {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let pid: String = std::fs::read_to_string(&file).unwrap().trim().to_owned();
    task.abort();
    let _joined: Result<Result<Finished, TestkitError>, _> = task.await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let alive: bool = std::process::Command::new("/bin/kill")
        .args(["-0", &pid])
        .status()
        .unwrap()
        .success();
    if alive {
        let _cleaned: std::io::Result<std::process::ExitStatus> =
            std::process::Command::new("/bin/kill")
                .args(["-KILL", &pid])
                .status();
    }
    let _removed: std::io::Result<()> = std::fs::remove_file(file);
    assert!(!alive, "cancelled runner left descendant {pid}");
}

#[tokio::test]
async fn a_timed_out_call_leaves_none_of_its_processes_behind() {
    let pids: PathBuf =
        std::env::temp_dir().join(format!("bb-proc-tree-{}.txt", std::process::id()));
    let _fresh: std::io::Result<()> = std::fs::remove_file(&pids);
    let script: String = format!(
        "sleep 30 & echo $! >> {0}; sleep 30 & echo $! >> {0}; wait",
        pids.display()
    );
    let call: Call = Call::new("sh", &std::env::temp_dir()).args(["-c", script.as_str()]);
    let outcome: Result<Finished, TestkitError> = call.finish(Duration::from_millis(500)).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let written: String = std::fs::read_to_string(&pids).unwrap();
    let _gone: std::io::Result<()> = std::fs::remove_file(&pids);
    let children: Vec<&str> = written.lines().collect();
    let alive: Vec<&&str> = children
        .iter()
        .filter(|pid: &&&str| {
            std::process::Command::new("kill")
                .args(["-0", pid])
                .status()
                .unwrap()
                .success()
        })
        .collect();
    assert!(
        matches!(outcome, Err(TestkitError::Timeout { .. })),
        "{outcome:?}"
    );
    assert_eq!(children.len(), 2, "{written}");
    assert!(alive.is_empty(), "children left running: {alive:?}");
}

#[tokio::test]
async fn stop_kills_the_runner_and_its_child() {
    let pids: PathBuf =
        std::env::temp_dir().join(format!("bb-stop-tree-{}.txt", std::process::id()));
    let _fresh: std::io::Result<()> = std::fs::remove_file(&pids);
    let script: String = format!("sleep 30 & echo $! >> {}; wait", pids.display());
    let stop: crate::RunHandle = crate::RunHandle::new();
    let call: Call = Call::new("sh", &std::env::temp_dir())
        .args(["-c", script.as_str()])
        .stoppable(stop.clone());
    let task: tokio::task::JoinHandle<Result<Finished, TestkitError>> =
        tokio::spawn(async move { call.finish(Duration::from_secs(10)).await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    stop.stop();
    let outcome: Result<Finished, TestkitError> = task.await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let written: String = std::fs::read_to_string(&pids).unwrap();
    let _gone: std::io::Result<()> = std::fs::remove_file(&pids);
    assert!(matches!(outcome, Err(TestkitError::Cancelled)));
    for pid in written.lines() {
        assert!(!std::process::Command::new("kill")
            .args(["-0", pid])
            .status()
            .unwrap()
            .success());
    }
}

#[tokio::test]
async fn a_dotnet_build_through_a_call_compiles_in_its_own_process() {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("Lib.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join("Code.cs"),
        "namespace Lib;\npublic static class Code { public static int One() => 1; }\n",
    )
    .unwrap();
    let log: PathBuf = dir.path().join("roslyn.log");
    let mut call: Call = Call::new("dotnet", dir.path()).args([
        "build",
        "Lib.csproj",
        "-c",
        "Debug",
        "-nologo",
        "-v",
        "q",
    ]);
    call.env
        .push(("RoslynCommandLineLogFile".into(), log.display().to_string()));
    call.succeed(Duration::from_secs(300)).await.unwrap();
    let compiles: String = std::fs::read_to_string(&log).unwrap();
    assert!(
        compiles.contains("CompilerServer: tool - using command line tool by design")
            && !compiles.contains("CompilerServer: server"),
        "{compiles}"
    );
}

/// BB-FEAT-127: a line shows in the handle while the process still runs,
/// from either pipe; the process goes on only once the test saw it.
#[tokio::test]
async fn output_lines_reach_the_handle_before_the_process_ends() {
    let gate: PathBuf =
        std::env::temp_dir().join(format!("bb-live-gate-{}.txt", std::process::id()));
    let _gone: std::io::Result<()> = std::fs::remove_file(&gate);
    let handle: RunHandle = RunHandle::new();
    let mut call: Call = Call::new("sh", &std::env::temp_dir())
        .args([
            "-c",
            "echo '[step] one' >&2; while [ ! -f \"$BB_GATE\" ]; do sleep 0.02; done; echo two",
        ])
        .stoppable(handle.clone());
    call.env
        .push(("BB_GATE".into(), gate.display().to_string()));
    let task: tokio::task::JoinHandle<Result<Finished, TestkitError>> =
        tokio::spawn(async move { call.finish(Duration::from_secs(30)).await });
    let started: std::time::Instant = std::time::Instant::now();
    let (first, seen): (Vec<String>, usize) = loop {
        let got: (Vec<String>, usize) = handle.lines_since(0);
        if !got.0.is_empty() || started.elapsed() > Duration::from_secs(10) {
            break got;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    assert_eq!(first, vec!["[step] one".to_owned()]);
    assert!(!task.is_finished(), "the line came while the process ran");
    std::fs::write(&gate, "go").unwrap();
    let done: Finished = task.await.unwrap().unwrap();
    assert_eq!(
        done.stdout, "two\n",
        "the report still holds the whole output"
    );
    assert_eq!(handle.lines_since(seen), (vec!["two".to_owned()], 2));
    let _cleaned: std::io::Result<()> = std::fs::remove_file(&gate);
}

/// A handle keeps the newest lines only; the count still counts every line.
#[test]
fn a_handle_keeps_the_newest_lines() {
    let handle: RunHandle = RunHandle::new();
    for n in 0..super::super::handle::LIVE_LINES + 3 {
        handle.push_line(&n.to_string());
    }
    let (lines, total): (Vec<String>, usize) = handle.lines_since(0);
    assert_eq!(
        (lines.len(), total),
        (
            super::super::handle::LIVE_LINES,
            super::super::handle::LIVE_LINES + 3
        )
    );
    assert_eq!(lines.first().map(String::as_str), Some("3"));
    let (tail, _): (Vec<String>, usize) = handle.lines_since(total - 1);
    assert_eq!(tail, vec![(total - 1).to_string()]);
}
