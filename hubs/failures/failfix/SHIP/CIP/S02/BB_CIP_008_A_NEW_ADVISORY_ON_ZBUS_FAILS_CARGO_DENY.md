# BB-CIP-008 — fix

id: BB-CIP-008
family: CIP
status: OBSERVED
source: branch `chore/readback-gaps`

## The fix that holds

In `bb_crates/`: `cargo update -p zbus` (`zbus` and `zbus_macros` 5.19.2,
`zvariant` 5.15.2, `zvariant_utils` 4.2.1). The command also moved seven
other lines to older `windows-sys` and `getrandom` versions; those were put
back, so only the four packages change.

## Proof

Local `cargo deny check`: red before, then
`advisories ok, bans ok, licenses ok, sources ok`. `cargo metadata --locked`
accepts the lock. The macOS dependency list (`cargo tree --target
aarch64-apple-darwin`, 373 lines) is the same before and after.
CI on the pushed head must show the dependency audit green before this is FIXED.

## Wrong fix

Ignoring the advisory in `deny.toml` because macOS never builds `zbus`: the
fixed version exists.

## Second time

Branch `fix/find-box-overflow`, RUSTSEC-2026-0752: the same command, 5.19.2 to
5.19.3; the other lines it moved were put back; the macOS list stays the same.
