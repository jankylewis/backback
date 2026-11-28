# BB-GAT-023 — A source guard read a directory as a file

id: BB-GAT-023
family: GAT
status: OBSERVED
date: 2026-11-28
signature: every_fixed_height_row_in_the_intel_view_is_a_one_line_row IsADirectory
source: `bb_crates/shell/desktop/src/intel/view/mod.rs:108`
source: `docs/release/scripts/gate.sh` on `bbeod-46-find-count`, 2026-11-28
observed: gate returned 381 passed, 1 failed; this guard panicked with IsADirectory after the panel became a concern directory
links: fix=yes lesson=yes evidence=no toolgap=none

## Cause

The guard iterated `src/intel/view` entries and passed each path to
`read_to_string`. `panels/` became an entry when the panel was split under
the 250-line cap. The guard's flat-file assumption was its own failure.

## Proof

The gate was red at this test, after 360 other desktop unit tests passed.
The updated guard walks nested directories and reads only `.rs` files. Its
focused run passed 1/1; the rerun gate passed 382/0 in 6 suites. The branch
has not merged, so this entry remains OBSERVED.
