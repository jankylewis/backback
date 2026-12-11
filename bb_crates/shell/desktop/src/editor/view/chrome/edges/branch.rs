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

    use super::current_branch;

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
}
