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
