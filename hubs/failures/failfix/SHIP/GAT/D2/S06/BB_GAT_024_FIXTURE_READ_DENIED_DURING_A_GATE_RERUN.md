# BB-GAT-024 — Embed the harness test fixture

id: BB-GAT-024
family: GAT
status: OBSERVED
date: 2026-11-29
source: `bb_crates/edge/dotnet/testkit/tests/common/bb_embedded.rs`
source: `bb_crates/edge/dotnet/testkit/tests/common/mod.rs`

The eleven `_Harness` inputs are included in the test binaries at compile
time. Testkit and CLI fixture copies write those bytes into private temp
folders; CLI tests that read the harness use an extracted per-process copy.
No test copy traverses the repository's `_Harness` tree at runtime.

The `fixture_copy_survives_denied_runtime_source_reads` integration test
failed with EPERM at the original `read_dir` under a macOS sandbox denial.
It passed with the embedded helper, failed again when the old helper was
restored, and passed after restoring the fix. The sandbox denial names the
source root; it does not prove which directory the historical gate denied.

After rebase onto PR 138, the branch gate ran 27 suites: 533 passed, nine
failed. Format, Clippy, sweep, and audit passed. The nine failures were the
absent pinned Apex CLI; the two reported dotnet tests and the fixture-copy
regression passed, with no EPERM in the gate log. This is a RED gate, not a
full green claim.

The rebase follow-up added `every_harness_fixture_file_is_embedded`, which
walks the source fixture tree and compares each file with `FILES`. Omitting
`.editorconfig` made it fail; restoring the entry made it pass. The first
branch gate ran 27 suites, 534 passed and 13 failed: four copies of the new
guard failed because a crate-relative path existed in testkit but not in
CLI binaries, and nine Apex tests lacked the private pinned CLI. Anchoring
the guard at the shared `bb_crates` ancestor made targeted testkit and CLI
runs pass. The second gate ran 27 suites, 538 passed and nine failed; all
four guard copies passed, and all nine failures reported the absent Apex CLI.
Format, Clippy, sweep (22 folders), and audit passed. Full gate remains RED.
