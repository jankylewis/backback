# BB-GAT-023 — Scan source trees as trees

id: BB-GAT-023
family: GAT
status: OBSERVED
date: 2026-11-28
source: `bb_crates/shell/desktop/src/intel/view/mod.rs:108`

A source guard that assumes a flat folder can fail or miss new code when
concerns move into subdirectories. Walk the tree and filter by source file
type; keep the real gate failure as the red witness.
