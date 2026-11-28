# BB-GAT-022 — Bound child and pipe waits

id: BB-GAT-022
family: GAT
status: OBSERVED
date: 2026-11-28
source: `bb_crates/edge/dotnet/bb_sdk/src/sdk/bb_no_servers.rs:54-137`
source: `bb_crates/edge/dotnet/bb_sdk/src/sdk/bb_no_servers.rs:185-222`

`no_servers::run` now drains both pipes concurrently, polls the direct child
under a 120 s deadline, ends its owned process group when the leader exits,
and bounds pipe collection to 2 s. A timed-out leader is killed by its owned
group and polled again for reaping. Every test fixture build using this shared
runner gets the deadline; `bb` CLI subprocess tests use `common::watch`.

The pipe-retaining descendant test failed on the old runner in 1.01 s and
passed with the change. The non-exiting leader test passed with an explicit
100 ms deadline; all three focused runner tests passed. A direct scratch
`bb test list --backend dotnet` returned six specs in 1029 ms. The isolated
full list test could not reach its Apex list call because Apex CLI was absent.
Final gate: format, Clippy, sweep and audit passed; 611 tests passed and 11
failed in 41 suites. Nine lacked the private Apex CLI; two separate fixture
permission failures are tracked in BB-GAT-024.
