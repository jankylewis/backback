//! The debug session: a thread that owns netcoredbg, and how a stop is read.
//! The types here are the channel between the window and that thread.

mod bb_worker;
pub(crate) mod control;
mod stops;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use bb_dotnet::{ProjectInfo, Solution, SolutionPath};

pub(crate) use bb_worker::start;

/// UI to session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    /// F5 while stopped.
    Continue,
    /// F10, F11, Shift+F11.
    Step(StepKind),
    /// Shift+F5: end the program and the session.
    Stop,
    /// A call-stack row was picked: its variables.
    Frame(i64),
    /// A file's breakpoints changed (0-based lines).
    Breakpoints(PathBuf, Vec<usize>),
    /// The exceptions to break on changed (the adapter's filter ids).
    Exceptions(Vec<String>),
    /// Ctrl+Shift+F10 while paused: run this file's 0-based line next
    /// (Set Next Statement, BBEOD05).
    SetNext(PathBuf, usize),
    /// A variable row was opened: its children (BB-FEAT-087).
    Expand(i64),
    /// The mouse rests on a name while paused: its value in `frame`
    /// (BB-FEAT-088); `token` is the hover's.
    Evaluate {
        expression: String,
        frame: i64,
        token: u64,
    },
}

/// A step command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StepKind {
    /// F10.
    Over,
    /// F11.
    Into,
    /// Shift+F11.
    Out,
}

/// One frame of a stop. `path` is `None` for code with no source (the
/// framework); such frames are listed but cannot be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    pub(crate) id: i64,
    pub(crate) name: String,
    pub(crate) path: Option<PathBuf>,
    /// 0-based.
    pub(crate) line: usize,
}

/// One variable: name and value as the adapter shows them; `reference`
/// names its children (0: none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Var {
    pub(crate) name: String,
    pub(crate) value: String,
    pub(crate) reference: i64,
}

/// Session to UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    /// Building the target.
    Building,
    /// The program runs.
    Running,
    /// Stopped: frames top first, and the top frame's variables. A stop on
    /// an exception names it, `Type: message`.
    Stopped {
        reason: String,
        exception: Option<String>,
        frames: Vec<Frame>,
        vars: Vec<Var>,
    },
    /// The variables of a picked frame.
    Variables { frame: i64, vars: Vec<Var> },
    /// An opened variable's children.
    Children { reference: i64, vars: Vec<Var> },
    /// A hovered name's value, or why it has none.
    Evaluated {
        token: u64,
        value: Result<Var, String>,
    },
    /// A debugged test ran to its end: its results, for its project's rows.
    TestResults {
        project: PathBuf,
        results: Vec<bb_testkit::SpecResult>,
    },
    /// Program or debugger output.
    Output(String),
    /// The adapter can move the next statement (`supportsGotoTargetsRequest`).
    CanSetNext(bool),
    /// A command the debugger refused; the session goes on, still paused.
    Refused(String),
    /// The session ended (program exit or Stop).
    Ended(String),
    /// The session could not start or broke.
    Failed(String),
}

/// What to debug: a `.csproj` (built first) or a `.dll`, every file's
/// breakpoints (0-based lines) and the exceptions to break on (the
/// adapter's filter ids).
pub(crate) struct Start {
    pub(crate) target: PathBuf,
    /// Debug one test of the test project `target`: (workspace root, test).
    /// The session then attaches to the paused test host.
    pub(crate) test: Option<(PathBuf, bb_testkit::Fqn)>,
    pub(crate) breakpoints: Vec<(PathBuf, Vec<usize>)>,
    pub(crate) exceptions: Vec<String>,
}

/// The console project to debug: the one holding the active file, else the
/// solution's first (test projects never).
pub(super) fn startup_project(view: &crate::ExplorerView) -> Option<(PathBuf, String)> {
    let solution: PathBuf = crate::intel::bb_worker::find_solution(&view.root)?;
    let listing: Solution = SolutionPath::new(solution)
        .and_then(|path: SolutionPath| Solution::load(&path))
        .ok()?;
    let apps: Vec<ProjectInfo> = listing
        .projects
        .iter()
        .filter_map(|project: &bb_dotnet::ProjectPath| ProjectInfo::load(project).ok())
        .filter(|info: &ProjectInfo| info.is_exe && !info.is_test)
        .collect();
    let active: Option<PathBuf> = view
        .tabs
        .active_tab()
        .map(|tab: &crate::editor::Tab| tab.path.clone());
    let pick: &ProjectInfo = apps
        .iter()
        .find(|info: &&ProjectInfo| holds(info, active.as_deref()))
        .or_else(|| apps.first())?;
    Some((pick.path.as_path().to_path_buf(), pick.name.clone()))
}

fn holds(info: &ProjectInfo, file: Option<&std::path::Path>) -> bool {
    let dir: Option<&std::path::Path> = info.path.as_path().parent();
    matches!((file, dir), (Some(file), Some(dir)) if file.starts_with(dir))
}

/// `--no-write` refuses Debug: a debug build writes bin/ and obj/.
pub(super) fn refused(view: &mut crate::ExplorerView) -> bool {
    if view.tabs.no_write() {
        view.report(&"Debug refused: --no-write keeps the solution unchanged (a debug build writes bin/ and obj/)");
    }
    view.tabs.no_write()
}
