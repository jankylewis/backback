//! MSBuild's diagnostic lines: `path(line,col): error CODE: message [project]`,
//! or `path : error CODE: message` when no line is to blame (BB-BUG-112).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Severity {
    Error,
    Warning,
}

/// One build error or warning, at a 1-based line and column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Issue {
    pub(crate) path: PathBuf,
    pub(crate) line: u32,
    pub(crate) column: u32,
    pub(crate) severity: Severity,
    /// `CS0103: The name 'x' does not exist in the current context`.
    pub(crate) text: String,
}

/// Every error and warning in `output`, once each (MSBuild repeats them in
/// its summary), errors first. A relative path is joined to `root`.
pub(crate) fn issues(output: &str, root: &Path) -> Vec<Issue> {
    let mut out: Vec<Issue> = Vec::new();
    for line in output.lines() {
        if let Some(issue) = parse(line.trim(), root).or_else(|| whole_file(line.trim(), root)) {
            if !out.contains(&issue) {
                out.push(issue);
            }
        }
    }
    out.sort_by_key(|issue: &Issue| issue.severity == Severity::Warning);
    out
}

fn parse(line: &str, root: &Path) -> Option<Issue> {
    let (place, rest): (&str, &str) = line.split_once("): ")?;
    let (path, position): (&str, &str) = place.rsplit_once('(')?;
    let mut numbers: std::str::Split<'_, char> = position.split(',');
    let line_no: u32 = numbers.next()?.trim().parse().ok()?;
    let column: u32 = numbers
        .next()
        .map_or(Some(1), |c: &str| c.trim().parse().ok())?;
    let (severity, text): (Severity, &str) = match rest.strip_prefix("error ") {
        Some(text) => (Severity::Error, text),
        None => (Severity::Warning, rest.strip_prefix("warning ")?),
    };
    Some(Issue {
        // An absolute path stays as it is.
        path: root.join(path.trim()),
        line: line_no,
        column,
        severity,
        text: message(text),
    })
}

/// An error about a file as a whole, at its first line.
fn whole_file(line: &str, root: &Path) -> Option<Issue> {
    let (path, text): (&str, &str) = line.split_once(" : error ")?;
    let (_, said): (&str, &str) = text.split_once(':')?;
    // The rows of a stack trace repeat the code: the first line says it all.
    if said.trim_start().starts_with("at ") {
        return None;
    }
    Some(Issue {
        path: root.join(path.trim()),
        line: 1,
        column: 1,
        severity: Severity::Error,
        text: message(text),
    })
}

/// The text without the project MSBuild adds at its end.
fn message(text: &str) -> String {
    text.rsplit_once(" [")
        .map_or(text, |(message, _): (&str, &str)| message)
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUTPUT: &str = "\
  Core -> /s/Core/bin/Debug/net10.0/Core.dll
/s/Core/Greeter.cs(7,9): error CS0103: The name 'x' does not exist in the current context [/s/Core/Core.csproj]
/s/Core/Greeter.cs(3,14): warning CS8618: Non-nullable field 'name' is uninitialized. [/s/Core/Core.csproj]
Build FAILED.
/s/Core/Greeter.cs(7,9): error CS0103: The name 'x' does not exist in the current context [/s/Core/Core.csproj]
Specs/A.cs(2,1): error CS1002: ; expected [/s/Specs/Specs.csproj]
    1 Warning(s)
    2 Error(s)";

    #[test]
    fn each_issue_once_errors_first_with_its_place_and_code() {
        let found: Vec<Issue> = issues(OUTPUT, Path::new("/s"));
        assert_eq!(found.len(), 3, "{found:?}");
        assert_eq!(found[0].path, PathBuf::from("/s/Core/Greeter.cs"));
        assert_eq!((found[0].line, found[0].column), (7, 9));
        assert_eq!(
            found[0].text,
            "CS0103: The name 'x' does not exist in the current context"
        );
        assert_eq!(
            found[1].path,
            PathBuf::from("/s/Specs/A.cs"),
            "relative paths join the root"
        );
        assert_eq!(found[2].severity, Severity::Warning);
    }

    /// BB-BUG-112: a feed that refuses, or a solution file that is no
    /// solution, has no line; its stack trace is not more errors.
    #[test]
    fn an_error_without_a_line_counts() {
        let output: &str = "\
/s/Core/Core.csproj : error NU1301: Unable to load the service index (feed): 401 [/s/All.slnx]
/s/Top.slnx : error MSB4025: The project file could not be loaded.
/s/Top.slnx : error MSB4025:    at System.Xml.XmlLoader.Load(XmlDocument doc)";
        let found: Vec<Issue> = issues(output, Path::new("/s"));
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].path, PathBuf::from("/s/Core/Core.csproj"));
        assert_eq!((found[0].line, &found[0].severity), (1, &Severity::Error));
        assert_eq!(
            found[0].text,
            "NU1301: Unable to load the service index (feed): 401"
        );
    }

    #[test]
    fn lines_that_are_not_diagnostics_are_ignored() {
        let none: Vec<Issue> = issues(
            "Build succeeded.\n    0 Warning(s)\n  Core -> /s/x.dll\n",
            Path::new("/s"),
        );
        assert_eq!(none, Vec::<Issue>::new());
    }
}
