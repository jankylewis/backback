# BB-BUG-098 — An unrestored Apex CLI was called too old

id: BB-BUG-098
family: TST
status: FIXED
date: 2026-12-01
signature: dotnet apex test exited with Some(1): Run "dotnet tool restore" to make the "apex" command available.
source: headmate report 2026-12-01 (screenshot: MbTx Tests panel, _MbDesktop, MbMobile and MbService expanded)
source: `bb_crates/edge/dotnet/testkit/src/backend/apex/bb_hint.rs`
observed: MbTx pins apex.cli 0.8.2-pre in `.config/dotnet-tools.json`; the package is not in this Mac's NuGet cache; `dotnet apex --version` in MbTx prints the restore line
cause: every failed Apex list got the IDE-mode hint of BB-BUG-061 ("an older one ignores those flags"), also when the CLI was not there at all
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Open a workspace that sets `apexTestkit.command` to `dotnet apex` and pins an
Apex CLI that is not restored. Open Tests and expand an Apex project. The row
showed the restore line of the .NET host, then a hint about an old CLI.
Not checked: an Apex run (the panel lists first, so a run is not reached).
