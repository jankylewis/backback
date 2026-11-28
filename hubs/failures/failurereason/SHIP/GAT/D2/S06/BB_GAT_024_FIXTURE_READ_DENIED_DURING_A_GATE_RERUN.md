# BB-GAT-024 — Fixture read denied during a gate rerun

id: BB-GAT-024
family: GAT
status: OPEN
date: 2026-11-29
signature: `common/mod.rs:100:42` `Operation not permitted`
source: `bb_crates/edge/dotnet/testkit/tests/common/mod.rs:98-106`
observed: two dotnet backend tests failed reading a fixture directory in the second local gate; each passed alone on rerun
links: fix=no lesson=no evidence=yes toolgap=none

The second BB-GAT-022 branch gate had 611 passes and 11 failures. Nine failures
were missing Apex CLI; `a_vstest_run_filters_parameterised_names_and_categories`
and `an_mtp_app_lists_and_runs_with_a_trx_result` instead failed at
`std::fs::read_dir(from)` with `Operation not permitted`. Both had passed in
the preceding gate, and both passed 1/1 in isolated reruns. The denied path
was not logged, so the cause, relation to gate load, and repeatability are
not proven. A future red should capture the path and its metadata before
attributing the failure to fixture contents or concurrency.
