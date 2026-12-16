//! BB-FEAT-123: the Explorer's name search over files and folders.

use std::path::{Path, PathBuf};

use crate::{matching_names, Entry, Explorer};

/// `src/Auth/LoginSpec.cs`, `src/Auth/Tokens/`, `docs/Login.md`,
/// `bin/Login.dll` (build output) and `README.md`.
fn workspace() -> (tempfile::TempDir, PathBuf) {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    for folder in ["src/Auth/Tokens", "docs", "bin"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    for file in [
        "src/Auth/LoginSpec.cs",
        "src/Auth/Tokens/Key.cs",
        "docs/Login.md",
        "bin/Login.dll",
        "README.md",
    ] {
        std::fs::write(root.join(file), "x").unwrap();
    }
    (dir, root)
}

fn names(tree: &Explorer) -> Vec<String> {
    tree.visible()
        .iter()
        .map(|(_, entry): &(usize, &Entry)| entry.name().to_owned())
        .collect()
}

#[test]
fn names_match_in_any_case_and_skip_build_output() {
    let (_dir, root): (tempfile::TempDir, PathBuf) = workspace();
    let found: Vec<PathBuf> = matching_names(&root, "LOGIN", 50);
    assert_eq!(
        found,
        vec![
            root.join("docs/Login.md"),
            root.join("src/Auth/LoginSpec.cs")
        ],
        "bin/ is skipped"
    );
    assert_eq!(
        matching_names(&root, "tokens", 50),
        vec![root.join("src/Auth/Tokens")]
    );
    assert_eq!(matching_names(&root, "  ", 50), Vec::<PathBuf>::new());
    assert_eq!(matching_names(&root, "o", 2).len(), 2, "capped");
}

#[test]
fn the_tree_shows_matches_and_the_way_down_then_gives_back_its_folders() {
    let (_dir, root): (tempfile::TempDir, PathBuf) = workspace();
    let mut tree: Explorer = Explorer::open(&root).unwrap();
    tree.toggle(&root.join("bin")).unwrap();
    let before: Vec<String> = names(&tree);
    let found: Vec<PathBuf> = matching_names(&root, "login", 50);
    assert_eq!(tree.show_only(&found), 2);
    assert!(tree.filtered());
    let root_name: String = tree.root().name().to_owned();
    assert_eq!(
        names(&tree),
        vec![
            root_name.as_str(),
            "docs",
            "Login.md",
            "src",
            "Auth",
            "LoginSpec.cs"
        ],
        "only the matches and the folders down to them"
    );
    assert!(tree.clear_filter());
    assert_eq!(
        names(&tree),
        before,
        "the user's open bin/ is back, src/ shut again"
    );
}

#[test]
fn a_matched_folder_shows_what_it_holds_once_opened() {
    let (_dir, root): (tempfile::TempDir, PathBuf) = workspace();
    let mut tree: Explorer = Explorer::open(&root).unwrap();
    let tokens: PathBuf = root.join("src/Auth/Tokens");
    assert_eq!(tree.show_only(std::slice::from_ref(&tokens)), 1);
    assert!(!names(&tree).contains(&"Key.cs".to_owned()), "folded");
    tree.toggle(&tokens).unwrap();
    assert!(names(&tree).contains(&"Key.cs".to_owned()), "opened");
    assert!(!names(&tree).contains(&"LoginSpec.cs".to_owned()));
    assert_eq!(tree.show_only(&[Path::new("/elsewhere").to_path_buf()]), 0);
    assert_eq!(names(&tree).len(), 1, "no match keeps the root row");
}
