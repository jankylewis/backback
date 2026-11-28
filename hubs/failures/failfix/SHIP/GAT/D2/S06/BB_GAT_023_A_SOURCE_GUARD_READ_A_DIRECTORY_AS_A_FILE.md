# BB-GAT-023 — Source guard follows concern directories

id: BB-GAT-023
family: GAT
status: OBSERVED
date: 2026-11-28
source: `bb_crates/shell/desktop/src/intel/view/mod.rs:108`

The guard uses a pending directory list, adds child directories, and checks
only Rust source files. This keeps the one-line row rule across a moved or
new concern directory. The original gate failed with `IsADirectory`; a
focused rerun passed 1/1 and the gate rerun passed 382/0 in 6 suites.
