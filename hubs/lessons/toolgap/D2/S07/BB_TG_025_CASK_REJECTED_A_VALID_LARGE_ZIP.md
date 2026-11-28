# BB-TG-025 — Cask rejected a valid large ZIP

id: BB-TG-025
family: GAT
status: OBSERVED
date: 2026-11-29
signature: refused: archive does not contain backback.app
source: `docs/release/cask/bb_make.sh`
source: `docs/release/cask/test_cask.py`
observed: a ZIP listing its app plist first and 20,000 later entries was refused as missing the app
links: fix=yes lesson=yes evidence=no toolgap=none

## Gap and cause

`unzip -Z1 | grep -q` found the plist, then `grep` closed its input early.
With `pipefail`, the producer's SIGPIPE made the whole pipeline fail. The same
pattern was present in the Developer ID checks in `bb_make.sh` and
`sign_release.sh`; neither later pipe was observed failing.

## Fix and proof

Read the complete producer output with `grep` redirected to `/dev/null`
instead of `grep -q`. The new large-ZIP test failed on the old script with
the signature above, then reached the Developer ID check on the fixed script.
A scratch copy with the old `-q` behavior made the test red again. Shell
syntax and repository audit passed. Merge and real signed-archive validation
remain pending, so this entry stays OBSERVED.
