# BB-GAT-022 — A full gate stalled in a .NET list test

id: BB-GAT-022
family: GAT
status: OBSERVED
date: 2026-11-28
signature: test bb_testing::list_leaves_the_built_solution_tree_unchanged ...
source: `docs/release/scripts/gate.sh --full` on PR #133 branch, 2026-11-28
source: `bb_crates/shell/bb_cli/tests/dotnet/bb_testing.rs:68-101`
source: `bb_crates/edge/dotnet/bb_sdk/src/sdk/bb_no_servers.rs:54-85`
source: `docs/plan/readback/V1/BBEOD07/MERGE.md` follow-up, 2026-11-29
observed: the test remained idle for over 7 minutes, its direct child was defunct, and the gate was stopped with exit 130
links: fix=yes lesson=yes evidence=yes toolgap=none

## What is proven

The earlier full local gate passed format and Clippy, then reached the
workspace tests. Its log stopped at this test, with a defunct direct child;
it was interrupted after seven minutes without a full verdict. The test's
fixture builds call `no_servers::run`, whose old `wait_with_output` waited for
pipe EOF before ending the child group. A descendant retaining stdout kept
that wait open after the leader exited: the watchdog regression failed on
the old code in 1.01 s and passed after the fix. This proves the runner's
failure mechanism. The exact descendant in the earlier gate was not captured.

The v1 release-prep branch repeated the idle wait for over five minutes. Its
test process was stopped so the remaining suites could finish; the full gate
reported 69 suites, 769 passed and 6 failed. Those six failures separately
reported the private Apex CLI absent (BB-TG-004); the runner failure mechanism was established by the later watchdog regression.

On the rebased branch the same test completed in the gate and failed because
the private Apex CLI was absent. The prior idle wait did not reproduce; its
cause remains open.

## Next proof

The isolated list test reached its Apex setup check and failed because the
pinned Apex CLI was absent on this machine. A full local gate verdict still
requires that tool, a green rerun and a consumer-visible check.
