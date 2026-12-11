# BB-CIP-007 — new `serde_json` advisories and a yanked `serde` fail `cargo deny`

id: BB-CIP-007
family: CIP
status: OBSERVED
date: 2026-12-11
signature: RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659
source: CI on PR #141 (`fix/apextest-attr`), step "Dependency audit", run 48736228620
links: fix=yes lesson=no evidence=no toolgap=none

## What it is

Three advisories were published upstream against `serde_json` 1.0.154, the
version `bb_crates/Cargo.lock` named. Master's last CI (2026-12-01) was
green. The local `cargo deny check` also flagged yanked `serde`,
`serde_core`, `serde_derive` 1.0.229 and `pin-project-lite` 0.2.17.
PR #141's code did not cause it. Same family as BB-CIP-006 and BB-CIP-003.

## How to confirm

`cargo deny check` in `bb_crates/` names the three ids and `serde_json` 1.0.154.
