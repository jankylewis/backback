//! Which files are C#: the editor's tab mark and server routing, the
//! Explorer's project icons and Quick Open's places all ask here.

use std::path::Path;

fn ext_is(path: &Path, wanted: &[&str]) -> bool {
    path.extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|ext: &str| wanted.iter().any(|w: &&str| ext.eq_ignore_ascii_case(w)))
}

/// A C# source file (`.cs`): Roslyn serves it (BB-BUG-090: a file of no
/// language never reaches Roslyn).
#[must_use]
pub fn is_csharp_source(path: &Path) -> bool {
    ext_is(path, &["cs"])
}

/// A project (`.csproj`): its folder is a project.
#[must_use]
pub fn is_project(path: &Path) -> bool {
    ext_is(path, &["csproj"])
}

/// A project or solution file (`.csproj`, `.sln`, `.slnx`): the Explorer
/// marks them.
#[must_use]
pub fn is_project_file(path: &Path) -> bool {
    ext_is(path, &["csproj", "sln", "slnx"])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn only_cs_csproj_sln_and_slnx_count_case_ignored() {
        assert!(super::is_csharp_source(Path::new("a/B.CS")));
        assert!(!super::is_csharp_source(Path::new("a/b.rs")));
        assert!(super::is_project(Path::new("a/B.csproj")));
        assert!(!super::is_project(Path::new("a/B.sln")));
        for file in ["a.sln", "a.slnx", "a.csproj"] {
            assert!(super::is_project_file(Path::new(file)), "{file}");
        }
        for file in ["Cargo.toml", "pyproject.toml", "a.cs"] {
            assert!(!super::is_project_file(Path::new(file)), "{file}");
        }
    }
}
