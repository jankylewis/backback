//! A failed Apex list, explained.

use crate::TestkitError;

/// What a failed list most often means: an Apex CLI without IDE mode, which
/// ignores `--list --json` and starts a plain `dotnet test` (BB-BUG-061).
pub(super) const IDE_HINT: &str = "the Apex CLI must list with `test --list --json` \
(IDE mode, Apex.Cli 0.8.2-pre or later); an older one ignores those flags. \
Set apexTestkit.command to one with IDE mode, or remove the apexTestkit.* \
keys to list and run with dotnet test";

/// What a failed list means when the .NET host says the tool is not there:
/// the workspace pins an Apex CLI that was never restored (BB-BUG-098).
pub(super) const RESTORE_HINT: &str = "the Apex CLI of this workspace is not installed: \
run `dotnet tool restore` in the workspace folder, or remove the apexTestkit.* \
keys to list and run with dotnet test";

/// The line the .NET host prints for a manifest tool that is not restored.
const NOT_RESTORED: &str = "dotnet tool restore";

/// The hint that fits `detail`, the output of a failed list.
fn hint_for(detail: &str) -> &'static str {
    if detail.contains(NOT_RESTORED) {
        RESTORE_HINT
    } else {
        IDE_HINT
    }
}

/// `error` with the hint that fits it after its detail when the list exited
/// non-zero: [`RESTORE_HINT`] for a tool that is not there, else [`IDE_HINT`].
pub(super) fn with_ide_hint(error: TestkitError) -> TestkitError {
    if let TestkitError::Failed { what, code, detail } = error {
        let hint: &str = hint_for(&detail);
        TestkitError::Failed {
            what,
            code,
            detail: format!("{detail}\n{hint}"),
        }
    } else {
        error
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use bb_dotnet::ProjectPath;

    use super::{IDE_HINT, RESTORE_HINT};
    use crate::backend::{ApexBackend, TempDir, Workspace};
    use crate::bb_engine::TestBackend;
    use crate::model::SpecList;
    use crate::parse::{ApexSettings, CommandLine};
    use crate::TestkitError;

    /// A command that runs `script` in `sh` and so stands in for an Apex CLI.
    fn cli(script: &str) -> CommandLine {
        CommandLine {
            program: "sh".to_owned(),
            prefix: vec!["-c".to_owned(), script.to_owned(), "apex".to_owned()],
        }
    }

    /// An Apex CLI from before IDE mode: it ignores `--list --json` and
    /// runs `dotnet test` on the project it is given, which fails.
    fn old_cli() -> CommandLine {
        cli("echo \"dotnet test $3 -c Debug --no-build\"; \
             echo 'error MSB4057: The target \"VSTest\" does not exist in the project.'; \
             exit 1")
    }

    /// `dotnet apex` in a workspace whose tool manifest pins an Apex CLI that
    /// was never restored: the .NET host says so and exits 1 (BB-BUG-098).
    fn unrestored_cli() -> CommandLine {
        cli(
            "echo 'Run \"dotnet tool restore\" to make the \"apex\" command available.' >&2; \
             exit 1",
        )
    }

    /// The detail of the failed list that `command` gives.
    async fn failed_list(command: CommandLine) -> String {
        let temp: TempDir = TempDir::new().unwrap();
        let project: ProjectPath = built_project(&temp);
        let backend: ApexBackend = ApexBackend::new(
            Workspace::at(temp.path().to_path_buf()),
            ApexSettings::defaults(),
        )
        .unwrap()
        .with_command(command);
        let listed: Result<SpecList, TestkitError> = backend.list(&project).await;
        match listed {
            Err(TestkitError::Failed { detail, .. }) => detail,
            other => panic!("{other:?}"),
        }
    }

    /// A project whose `TargetPath` is a built file, so listing needs no build.
    fn built_project(temp: &TempDir) -> ProjectPath {
        let bin: PathBuf = temp.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("Specs.dll"), "not a real assembly").unwrap();
        let project: PathBuf = temp.path().join("Specs.csproj");
        let text: String = format!(
            "<Project><PropertyGroup><TargetPath>{}</TargetPath></PropertyGroup></Project>",
            bin.join("Specs.dll").display()
        );
        std::fs::write(&project, text).unwrap();
        ProjectPath::from_path(project)
    }

    #[tokio::test]
    async fn a_list_by_an_apex_cli_without_ide_mode_says_how_to_fix_it() {
        let detail: String = failed_list(old_cli()).await;
        assert!(detail.contains("MSB4057"), "{detail}");
        assert!(detail.ends_with(IDE_HINT), "{detail}");
    }

    #[tokio::test]
    async fn a_list_by_an_apex_cli_that_is_not_restored_says_to_restore_it() {
        let detail: String = failed_list(unrestored_cli()).await;
        assert!(detail.ends_with(RESTORE_HINT), "{detail}");
        assert!(!detail.contains("an older one"), "{detail}");
    }
}
