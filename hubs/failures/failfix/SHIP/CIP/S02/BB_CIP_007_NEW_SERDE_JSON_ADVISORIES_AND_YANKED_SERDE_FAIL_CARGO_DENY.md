# BB-CIP-007 — fix

id: BB-CIP-007
family: CIP
status: OBSERVED
source: branch `fix/apextest-attr` (PR #141)

## The fix that holds

In `bb_crates/`: `cargo update -p serde_json` (1.0.154 -> 1.0.157), then
`cargo update -p serde -p serde_core -p serde_derive -p pin-project-lite`
(serde 1.0.230, pin-project-lite 0.2.19). Only `Cargo.lock` changes.

## Proof

Local `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.
CI on the pushed head must show the dependency audit green before this is FIXED.

## Wrong fix

Ignoring the advisories in `deny.toml`: the fixed versions exist.
