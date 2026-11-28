# BB-GAT-021 — Quit setup reports Roslyn failure with evidence

id: BB-GAT-021
family: GAT
status: OBSERVED
date: 2026-11-29
source: `bb_crates/shell/desktop/tests/orphans/run.rs`
source: `bb_crates/shell/desktop/src/app/script/mod.rs`
source: `.github/bb_scripts/ci_tests.sh`

The script's `wait:ready` now reports C# Ready, failure or timeout with the
window state. Full-fixture scenarios wait for active side servers before
marking or starting Debug. Setup stops on a failed wait; after a mark, a
missing expected process gets up to 120 seconds. Before fixture
cleanup, the assertion includes app stderr, the live owned process tree and
the three language server logs (last 16,000 characters each). CI runs them in
a separate one-worker phase, away from other parallel Roslyn launches.

The setup signal test was red 0/1 with a timeout-blind decision, green 1/1 after, and
red 0/1 with the signal check reverted. The local quit scenario passed 1/1
in 5.78 s with no processes left; the final orphan suite passed 11/11 in
40.21 s, including an independent owned-log fixture.
The first two local gates passed 373/0 tests but failed Clippy lints introduced
in the fix; both lints were corrected. CI on this branch remains to be checked.

The third local gate was red 372/1: one SIGKILL setup had C# Ready but had
not observed Rust within the initial 30-second post-mark grace. Its log
proved Rust absent from the live tree at that point; whether Rust started
later is unobserved. The grace is now 120 seconds, and the failure output
includes Rust and Python logs too. Focused SIGKILL and log-fixture tests
passed 1/1 each.

The fourth gate was red 372/1: a debugging setup saw Python still starting
after F5, with no Pyright process at the deadline. The script now waits for
the active side servers before F5. The log reader also searches the side
workers' root folders, where their logs are written. The readiness unit test
passed 1/1 and the revised orphan suite passed 11/11 in 43.03 s; the full
final gate passed: fmt, Clippy, tests 374/0 in three suites, sweep and audit
all returned zero. CI remains pending.
