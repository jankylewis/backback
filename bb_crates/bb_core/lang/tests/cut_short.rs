//! A walk cut short by its deadline proves no language absent (BB-BUG-103):
//! a cold disk after an install ran out the budget before the first C#
//! file, and the window opened with C# off and "No C# project here".

use std::path::PathBuf;
use std::time::Duration;

use bb_lang::fixtures::FIXTURES;
use bb_lang::{detect_until, Detection, Lang, LangSet, Langs, Tool, DETECT_BUDGET};

#[test]
fn a_walk_cut_short_keeps_every_ticked_language_present() {
    let base: tempfile::TempDir = tempfile::tempdir().unwrap();
    let csharp: LangSet = LangSet::of(&[Lang::CSharp]);
    let root: PathBuf = FIXTURES[0].write(base.path()).unwrap();
    let cut: Detection = detect_until(&root, csharp, Duration::ZERO);
    assert!(!cut.complete);
    assert!(cut.found.is_empty());
    let langs: Langs = Langs::new(csharp, cut.present(csharp));
    assert!(langs.allows(Tool::Roslyn));
    assert_eq!(langs.status(), "C#");
}

#[test]
fn a_whole_walk_still_says_a_ticked_language_is_missing() {
    let base: tempfile::TempDir = tempfile::tempdir().unwrap();
    let csharp: LangSet = LangSet::of(&[Lang::CSharp]);
    let root: PathBuf = FIXTURES[1].write(base.path()).unwrap();
    let whole: Detection = detect_until(&root, csharp, DETECT_BUDGET);
    assert!(whole.complete);
    let langs: Langs = Langs::new(csharp, whole.present(csharp));
    assert!(!langs.allows(Tool::Roslyn));
    assert_eq!(langs.status(), "No C# project here");
}
