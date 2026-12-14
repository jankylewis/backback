//! The filter's read of the sources: which projects' own `.cs` files hold
//! its word, and which tests carry the filter in their head, attributes
//! through name (BB-BUG-101: an ADO case id such as `[AdoCase(60574)]` or a
//! display name is in no test's full name).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use bb_search::{Filter, Found, Hit, Query, SearchError};
use bb_syntax::{Syntax, TestMethod, Tree};
use bb_testkit::Fqn;

/// Tests named by their head, as `(class, method)`: the class as a full
/// name has it (`Outer+Inner`), the method without its arguments.
pub(crate) type Named = BTreeSet<(String, String)>;

/// The most matching lines read per project.
const HITS: usize = 10_000;

/// What the read found: the `candidates` whose own sources hold the word,
/// and the tests whose head holds `lowered` (the whole filter, lower case).
pub(crate) fn holding(
    candidates: &[PathBuf],
    all: &[PathBuf],
    word: &str,
    lowered: &str,
) -> (Vec<PathBuf>, Named) {
    let Ok(query): Result<Query, SearchError> = Query::parse(&word.to_lowercase()) else {
        return (Vec::new(), Named::new());
    };
    let stop: AtomicBool = AtomicBool::new(false);
    let mut projects: Vec<PathBuf> = Vec::new();
    let mut files: BTreeSet<PathBuf> = BTreeSet::new();
    for project in candidates {
        let Some(dir): Option<&Path> = project.parent() else {
            continue;
        };
        let found: Found = bb_search::search_in(dir, &own_sources(dir, all), &query, HITS, &stop);
        if !found.hits.is_empty() {
            projects.push(project.clone());
        }
        files.extend(found.hits.into_iter().map(|hit: Hit| hit.path));
    }
    (projects, named(&files, lowered))
}

/// The tests in `files` whose head holds `lowered`.
fn named(files: &BTreeSet<PathBuf>, lowered: &str) -> Named {
    let mut out: Named = Named::new();
    let Ok(mut syntax): Result<Syntax, bb_syntax::SyntaxError> = Syntax::new() else {
        return out;
    };
    for file in files {
        let Ok(text): Result<String, std::io::Error> = std::fs::read_to_string(file) else {
            continue;
        };
        let Ok(tree): Result<Tree, bb_syntax::SyntaxError> = syntax.parse(&text, None) else {
            continue;
        };
        let rope: bb_text::Rope = bb_text::Rope::from_str(&text);
        out.extend(
            bb_syntax::test_methods(&tree, &rope)
                .into_iter()
                .filter(|method: &TestMethod| method.head.to_ascii_lowercase().contains(lowered))
                .map(|method: TestMethod| (method.class, method.name)),
        );
    }
    out
}

/// Whether `named` holds the test `fqn`.
pub(crate) fn names(named: &Named, fqn: &Fqn) -> bool {
    let parts: bb_testkit::FqnParts<'_> = fqn.parts();
    let method: &str = parts.spec.split('(').next().unwrap_or(parts.spec);
    named
        .iter()
        .any(|(class, name): &(String, String)| class == parts.class && name == method)
}

/// `*.cs` under `dir`, without the folders of other projects inside it.
fn own_sources(dir: &Path, all: &[PathBuf]) -> Filter {
    let mut globs: String = String::from("*.cs");
    for inside in all
        .iter()
        .filter_map(|project: &PathBuf| project.parent()?.strip_prefix(dir).ok())
        .filter(|inside: &&Path| !inside.as_os_str().is_empty())
    {
        globs.push_str(",!");
        globs.push_str(&inside.to_string_lossy());
    }
    Filter::parse(&globs)
        .or_else(|_: SearchError| Filter::parse("*.cs"))
        .unwrap_or_default()
}

/// Why no row shows for the search: no source holds its word; a test's
/// head holds it but the last build has no such test (BB-BUG-105); or the
/// word is in the sources but in no test's name or attributes.
pub(super) fn not_shown(search: &super::Search, held: bool) -> String {
    let text: &str = super::word(&search.text).unwrap_or_default();
    if let Some((class, method)) = search.named.first() {
        return format!(
            "\"{}\" is in {class}.{method}, but the last build has no such test: Build the project to list it",
            search.text
        );
    }
    if held {
        format!("No test's name or attributes hold \"{}\"", search.text)
    } else {
        format!("No test source holds \"{text}\"")
    }
}

/// The test the search named first, if any.
pub(crate) fn first_named(search: &super::Search, filter: &str) -> Option<String> {
    search
        .named(filter)
        .first()
        .map(|(class, method): &(String, String)| format!("{class}.{method}"))
}
