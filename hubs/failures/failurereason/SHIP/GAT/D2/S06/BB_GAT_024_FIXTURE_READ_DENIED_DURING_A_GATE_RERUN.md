# BB-GAT-024 — Fixture read denied during a gate rerun

id: BB-GAT-024
family: GAT
status: OBSERVED
date: 2026-11-29
signature: `common/mod.rs:100:42` `Operation not permitted`
source: `bb_crates/edge/dotnet/testkit/tests/common/mod.rs:15-22` at `origin/master`
source: `bb_crates/shell/bb_cli/tests/dotnet/bb_testing.rs:35-47` at `origin/master`
observed: seven harness tests hit EPERM in one local gate; a sandbox denial of the `_Harness` source root reproduces the same panic
links: fix=yes lesson=yes evidence=yes toolgap=none

The BB-GAT-022 gate log shows `a_backend_that_builds_first_runs_an_unbuilt_project`
passed, then seven harness tests failed at `read_dir(from)` with EPERM. The
saved log counts 611 passes and 11 failures: seven EPERM and four missing
Apex CLI. The earlier READY note counted only two EPERM failures. The fixture
helper traversed the repository's `_Harness` source root and its
three subdirectories at test runtime. A macOS sandbox denying reads of that
root reproduces the original line 100 panic; the RED names the root when
path diagnostics are enabled. The old log did not record `from`, so its
exact denied directory and macOS denial reason remain unproven. The CLI
test and Roslyn test helpers used the same runtime source-copy pattern.
