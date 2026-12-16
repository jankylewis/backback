# BB-TG-027 — The readback pointer misses until a goto

id: BB-TG-027
family: TG
status: OBSERVED
date: 2026-12-16
signature: `click:21:12` right after `open:` leaves `line=1 col=1`; `rclick:` opens no menu
source: `shell/desktop/src/app/script/bb_pointer.rs`
observed: BB-BUG-108 readback on MbTx; the same steps after `goto:21:10` hit the right char
links: fix=no lesson=yes evidence=no toolgap=none

## Gap and cause

The pointer reads the editor list's bounds and scroll offset; before the
editor list was scrolled once (`goto`), they seem not to place the row.
Cause not proven yet.

## Workaround

Run `goto:<line>:<col>` before `click:`, `hover:` or `rclick:` on that line.
