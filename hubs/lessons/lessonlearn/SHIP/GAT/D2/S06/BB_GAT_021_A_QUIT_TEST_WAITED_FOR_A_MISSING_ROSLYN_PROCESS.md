# BB-GAT-021 — A setup wait must retain its failure

id: BB-GAT-021
family: GAT
status: OBSERVED
date: 2026-11-29
source: PR #133 CI run 45985075288; PR #136 CI run 46175780853
source: `bb_crates/shell/desktop/tests/orphans/run.rs`

The quit scenario never reached quit in either red CI run. A marker printed
after `wait:ready` did not mean readiness; the wait had timed out, then the
test waited again for a process it had not seen. A test setup must distinguish
ready, failed and timed out, and publish logs and process state before cleanup.
Parallel CI clients sharing an installed Roslyn cache also need an isolated
phase when a scenario's purpose is to prove process cleanup.
When setup needs all active servers, wait for their readiness before sending
the next action; C# Ready alone does not establish Rust or Python readiness.
