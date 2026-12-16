//! The workspace's current git branch, shown in yellow at the right of the
//! title bar (BB-FEAT-120). Read from `HEAD` of the nearest repository at or
//! above the root, a worktree's `.git` file included; a detached `HEAD`
//! shows its short commit; no repository shows nothing.

use std::path::{Path, PathBuf};

/// The branch name, a short commit when detached, or `None`.
pub(crate) fn current_branch(root: &Path) -> Option<String> {
    let git_dir: PathBuf = root.ancestors().find_map(git_dir_at)?;
    let head: String = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
    branch_of(head.trim())
}

/// `HEAD` and the commit it stands on: it changes on a branch switch, a
/// pull, a commit or a reset (BB-BUG-107). `None` outside a repository.
pub(crate) fn head_state(root: &Path) -> Option<String> {
    let git_dir: PathBuf = root.ancestors().find_map(git_dir_at)?;
    let head: String = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
    let head: &str = head.trim();
    let Some(name): Option<&str> = head.strip_prefix("ref: ") else {
        return Some(head.to_owned());
    };
    // A worktree keeps its branches in the main repository's folder.
    let common: PathBuf = std::fs::read_to_string(git_dir.join("commondir")).map_or_else(
        |_: std::io::Error| git_dir.clone(),
        |dir: String| git_dir.join(dir.trim()),
    );
    let loose: Option<String> = std::fs::read_to_string(common.join(name))
        .or_else(|_: std::io::Error| std::fs::read_to_string(git_dir.join(name)))
        .ok();
    let commit: String = loose.map_or_else(
        || packed(&common, name),
        |text: String| text.trim().to_owned(),
    );
    Some(format!("{head} {commit}"))
}

/// The commit `packed-refs` holds for `name`, or nothing.
fn packed(common: &Path, name: &str) -> String {
    std::fs::read_to_string(common.join("packed-refs"))
        .unwrap_or_default()
        .lines()
        .find_map(|line: &str| {
            line.strip_suffix(name)?
                .strip_suffix(' ')
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

/// `dir/.git` as a folder, or the folder a worktree's `.git` file names.
fn git_dir_at(dir: &Path) -> Option<PathBuf> {
    let dot: PathBuf = dir.join(".git");
    if dot.is_dir() {
        return Some(dot);
    }
    let text: String = std::fs::read_to_string(&dot).ok()?;
    let target: &str = text.trim().strip_prefix("gitdir:")?.trim();
    Some(dir.join(target))
}

fn branch_of(head: &str) -> Option<String> {
    if let Some(name) = head.strip_prefix("ref: refs/heads/") {
        return Some(name.to_owned());
    }
    let short: String = head.chars().take(7).collect();
    let commit: bool = short.len() == 7 && short.chars().all(|c: char| c.is_ascii_hexdigit());
    commit.then_some(short)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{current_branch, head_state};

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn a_repository_names_its_branch_from_any_folder_inside_it() {
        let base: tempfile::TempDir = tempfile::tempdir().unwrap();
        write(&base.path().join(".git/HEAD"), "ref: refs/heads/feat/x\n");
        let inner: PathBuf = base.path().join("src/app");
        std::fs::create_dir_all(&inner).unwrap();
        assert_eq!(current_branch(&inner).as_deref(), Some("feat/x"));
        assert_eq!(current_branch(base.path()).as_deref(), Some("feat/x"));
    }

    #[test]
    fn a_worktree_reads_the_head_its_git_file_names() {
        let base: tempfile::TempDir = tempfile::tempdir().unwrap();
        let admin: PathBuf = base.path().join("main/.git/worktrees/wt");
        write(&admin.join("HEAD"), "ref: refs/heads/topic\n");
        let tree: PathBuf = base.path().join("wt");
        write(
            &tree.join(".git"),
            &format!("gitdir: {}\n", admin.display()),
        );
        assert_eq!(current_branch(&tree).as_deref(), Some("topic"));
    }

    #[test]
    fn a_detached_head_shows_its_short_commit_and_no_repository_shows_none() {
        let base: tempfile::TempDir = tempfile::tempdir().unwrap();
        let plain: PathBuf = base.path().join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        assert_eq!(current_branch(&plain), None);
        write(&base.path().join(".git/HEAD"), "b36da0f1234567890abcdef\n");
        assert_eq!(current_branch(&plain).as_deref(), Some("b36da0f"));
        write(&base.path().join(".git/HEAD"), "garbage\n");
        assert_eq!(current_branch(&plain), None);
    }

    /// BB-BUG-107: a switch, a pull and a packed branch each change it.
    #[test]
    fn the_head_state_follows_switches_pulls_and_packed_branches() {
        let base: tempfile::TempDir = tempfile::tempdir().unwrap();
        let git: PathBuf = base.path().join(".git");
        assert_eq!(head_state(base.path()), None);
        write(&git.join("HEAD"), "ref: refs/heads/a\n");
        write(&git.join("refs/heads/a"), "1111\n");
        let first: Option<String> = head_state(base.path());
        assert_eq!(first.as_deref(), Some("ref: refs/heads/a 1111"));
        write(&git.join("refs/heads/a"), "2222\n");
        assert_eq!(
            head_state(base.path()).as_deref(),
            Some("ref: refs/heads/a 2222")
        );
        write(&git.join("HEAD"), "ref: refs/heads/b\n");
        write(&git.join("packed-refs"), "# pack\n3333 refs/heads/b\n");
        assert_eq!(
            head_state(base.path()).as_deref(),
            Some("ref: refs/heads/b 3333")
        );
        let admin: PathBuf = git.join("worktrees/wt");
        write(&admin.join("HEAD"), "ref: refs/heads/a\n");
        write(&admin.join("commondir"), "../..\n");
        let tree: PathBuf = base.path().join("wt");
        write(
            &tree.join(".git"),
            &format!("gitdir: {}\n", admin.display()),
        );
        assert_eq!(head_state(&tree).as_deref(), Some("ref: refs/heads/a 2222"));
    }
}
