# BB-GAT-021 — A quit test waited for a missing Roslyn process

id: BB-GAT-021
family: GAT
status: OBSERVED
date: 2026-11-27
signature: servers missing ["Microsoft.CodeAnalysis.LanguageServer"], mark bb_mark up printed true
source: PR #133 CI run 45985075288, `no_orphan_servers` quit test
source: PR #136 CI run 46175780853, `no_orphan_servers` quit test
source: `bb_crates/shell/desktop/tests/orphans/run.rs`
observed: CI failed in setup at 240.440 s and 240.239 s, before sending quit
links: fix=yes lesson=yes evidence=yes toolgap=none

## What is proven

`up` waits up to 240 s for every wanted process. In this run it saw Rust and
Python, but never a Roslyn process. The app's `wait:ready` timed out at 180 s
and then printed `bb_mark up`; the test kept waiting for Roslyn. The quit
test's `go()` and quit assertion follow `up`, so neither ran. This is a setup
failure, not observed evidence that quitting left an orphan.

The prior PR #133 CI run 45983707640 passed this test in 15.469 s, and the
later run passed other Roslyn tests. On the same branch, the test passed alone
locally in 5.96 s and all 9 orphan scenarios passed in 46.06 s with one
test thread. Why Roslyn was absent in that one CI process remains unproven:
the app's temporary server log and process state were not retained.

## Second CI run

Run 46175780853 used four nextest workers (`ci_tests.sh:53`). The quit
scenario's captured stderr contains Roslyn's `Failed to save MEF cache` and
`IOException: ... mef-composition already exists` in the installed tool
directory. This proves a shared cache collision occurred during setup.
The Roslyn process's final state is not in the log, so that collision causing
the missing process is an inference, not an observed exit. This run also
waited 240.239 s, never sent quit, and discarded the worker log.

## Next proof

The branch fix runs orphan scenarios separately with one worker and captures
the C# status, server log and owned process tree in the failure output. CI on
this branch must confirm the full suite; a green local run alone does not
prove the runner race is gone.

Local gate reruns also showed Rust absent at a 30-second post-mark check
(372/1) and Python still starting after F5 at 120 seconds (372/1). The
full-fixture scripts now wait for active side servers before their action.
Their revised serial suite passed 11/11; the branch gate passed 374/0 across
three suites. These local observations do not prove the first CI run's cause.
