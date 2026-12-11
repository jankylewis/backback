# BB-TG-004 — The Apex CLI is not on nuget.org, so CI cannot run 9 ApexTestkit tests

id: BB-TG-004
for: BB-CIP-001
status: OBSERVED
date: 2026-11-01
source: `bb_crates/shell/bb_cli/tests/dotnet/bb_testing.rs` (`apex_command`)
source: `bb_crates/edge/dotnet/testkit/tests/common/mod.rs` (`apex_command`)
source: `.github/workflows/bb_ci.yml` (Tests `--skip`)
observed: CI runs 41325098190 and 41326263469: 9 tests panicked "apex.cli
  0.8.2-pre is not installed"; nuget.org returns 404 for `apex.cli`

`apex.cli 0.8.2-pre` comes from a private feed; this repo is public and
holds no credentials. CI skips by name exactly the 9 tests whose body calls
the Apex CLI helpers (3 in `bb_cli/tests/dotnet/bb_testing.rs`, 6 in
`testkit/tests/harness.rs`; found by a scan, listed in `bb_ci.yml`). The local
gate runs them. On the BBEOD07 rebase onto master `017281b`, the full local
gate reported 9 failures from this absent package (70 suites, 785 passed,
9 failed total). The preceding run also caught a progress line-cap violation,
which was fixed before the final gate.

Wanted: a public Apex CLI package, or a CI secret approved by the headmate.

2026-12-11 (branch `fix/apextest-attr`): the local NuGet cache no longer held
`apex.cli`; the gate (scope backback, bb, bb-syntax) reported 10 suites,
449 passed, 3 failed: the 3 `bb_testing` tests above, at the package check
before any backback code ran. Restoring needs the private feed.
After the `Cargo.lock` update (BB-CIP-007) the whole-workspace gate reported
70 suites, 798 passed, 9 failed: exactly the 9 tests CI skips, all at the
same package check.
