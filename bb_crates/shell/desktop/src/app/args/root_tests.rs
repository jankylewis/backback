//! BBEOD33 item 1: the folder a file argument opens.

use std::path::PathBuf;

use super::bb_root::{project_root, walk};

fn tree(files: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let root: PathBuf = dir.path().to_path_buf();
    for file in files {
        let path: PathBuf = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "x\n").unwrap();
    }
    (dir, root)
}

#[test]
fn a_file_roots_at_the_nearest_solution_and_without_one_keeps_its_folder() {
    let (_dir, root): (tempfile::TempDir, PathBuf) = tree(&[
        "App.sln",
        "src/Core/A.cs",
        "src/Lib/Lib.slnx",
        "src/Lib/B.cs",
    ]);
    assert_eq!(
        project_root(&root.join("src/Core/A.cs"), None),
        Some(root.clone())
    );
    assert_eq!(
        project_root(&root.join("src/Lib/B.cs"), None),
        Some(root.join("src/Lib"))
    );
    let (_bare, bare): (tempfile::TempDir, PathBuf) = tree(&["notes/x.cs"]);
    assert_eq!(project_root(&bare.join("notes/x.cs"), None), None);
}

#[test]
fn the_walk_stops_at_a_git_root_and_never_reaches_home() {
    let (_dir, root): (tempfile::TempDir, PathBuf) =
        tree(&["App.sln", "repo/.git/HEAD", "repo/src/A.cs"]);
    let folder: PathBuf = root.join("repo/src");
    assert_eq!(walk(&folder, None), vec![folder.clone(), root.join("repo")]);
    assert_eq!(
        project_root(&root.join("repo/src/A.cs"), None),
        None,
        "the solution above the git root is outside the walk"
    );
    let (_home_dir, home): (tempfile::TempDir, PathBuf) = tree(&["App.sln", "code/src/A.cs"]);
    assert_eq!(
        walk(&home.join("code/src"), Some(&home)),
        vec![home.join("code/src"), home.join("code")]
    );
    assert_eq!(
        project_root(&home.join("code/src/A.cs"), Some(&home)),
        None,
        "a solution in the home folder is never a root"
    );
}
