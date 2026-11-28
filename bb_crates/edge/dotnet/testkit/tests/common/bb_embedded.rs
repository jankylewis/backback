//! The `_Harness` test fixture is compiled into its test binaries.

use std::path::{Path, PathBuf};

const FILES: [(&str, &[u8]); 11] = [
    (".editorconfig", include_bytes!("../../../../../shell/desktop/fixtures/_Harness/.editorconfig")),
    (
        "Core/Greeter.cs",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/Core/Greeter.cs"),
    ),
    (
        "Core/_Core.csproj",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/Core/_Core.csproj"),
    ),
    ("Harness.slnx", include_bytes!("../../../../../shell/desktop/fixtures/_Harness/Harness.slnx")),
    (
        "XunitPlaywright/HomePageSpec.cs",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/XunitPlaywright/HomePageSpec.cs"),
    ),
    (
        "XunitPlaywright/_XunitPlaywright.csproj",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/XunitPlaywright/_XunitPlaywright.csproj"),
    ),
    (
        "_NUnitApex/Directory.Build.props",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/_NUnitApex/Directory.Build.props"),
    ),
    (
        "_NUnitApex/GreeterSpec.cs",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/_NUnitApex/GreeterSpec.cs"),
    ),
    (
        "_NUnitApex/OutcomeSpec.cs",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/_NUnitApex/OutcomeSpec.cs"),
    ),
    (
        "_NUnitApex/_NUnitApex.csproj",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/_NUnitApex/_NUnitApex.csproj"),
    ),
    (
        "_NUnitApex/harness.runsettings",
        include_bytes!("../../../../../shell/desktop/fixtures/_Harness/_NUnitApex/harness.runsettings"),
    ),
];

pub fn copy_to(root: &Path) {
    for (relative, bytes) in FILES {
        let path: PathBuf = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
}

#[test]
fn every_harness_fixture_file_is_embedded() {
    let fixture: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|dir: &Path| dir.join("shell/desktop/fixtures/_Harness"))
        .find(|dir: &PathBuf| dir.is_dir())
        .unwrap();
    let embedded: std::collections::BTreeSet<&str> = FILES
        .iter()
        .map(|(relative, _bytes): &(&str, &[u8])| *relative)
        .collect();
    let mut pending: Vec<PathBuf> = vec![fixture.clone()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path: PathBuf = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let relative: &str = path.strip_prefix(&fixture).unwrap().to_str().unwrap();
            assert!(
                embedded.contains(relative),
                "fixture file missing from FILES: {relative}"
            );
        }
    }
}
