# BB-CIP-008 — a new `zbus` advisory fails `cargo deny`

id: BB-CIP-008
family: CIP
status: OBSERVED
date: 2026-12-29
signature: RUSTSEC-2026-0724, RUSTSEC-2026-0752
source: CI on PR #155 (`feat/output-dock`), step "Dependency audit", run 52508050480
links: fix=yes lesson=no evidence=no toolgap=none

## What it is

An advisory was published upstream against `zbus` 5.19.0, the version
`bb_crates/Cargo.lock` named. PR #155 changes no dependency; master pins the
same version. `zbus` comes in only through `gpui_linux`, so it is not in the
macOS app. Same family as BB-CIP-006 and BB-CIP-007.

The red step also hides the one after it: "Backback audit" was skipped, so
run `bb audit` locally while this is red.

## How to confirm

`cargo deny check advisories` in `bb_crates/` names the id and `zbus` 5.19.0.
`cargo tree -i zbus --target aarch64-apple-darwin` prints nothing.

## Seen again

2027-01-02, PR #158, run 53269227418: RUSTSEC-2026-0752 against `zbus` 5.19.2.
