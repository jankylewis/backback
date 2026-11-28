# BB-TG-024 — Screenshot of a visible bundle window failed

id: BB-TG-024
family: TG
status: OBSERVED
date: 2026-11-29
signature: could not create image from window
source: `docs/plan/readback/V1/BBEOD07/MERGE.md` follow-up
observed: bundle verifier found an on-screen window, but `screencapture -l` made no image
links: fix=no lesson=no evidence=no toolgap=none

The first `verify_bundle.sh` run opened a visible window and quit with zero
leftover processes. A second run with the optional screenshot path found a
window, then `screencapture -l` printed the signature above and exited nonzero.
The screenshot path was absent. The script's cleanup left no bundle process.

The cause is not proven. Check Screen Recording permission and the exact
window's lifetime before relying on a future screenshot. Window presence is
verified; visual content is unverified for this candidate.

After the BBEOD46 rebase, `verify_bundle.sh` again saw a window and a clean
quit. A separate Computer Use attach after the app had closed returned
`cgWindowNotFound`. That result does not establish the screenshot failure's
cause; neither attempt verified window pixels.
