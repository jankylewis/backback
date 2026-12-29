# BB-TG-028 — No picture of the app while it is covered or the screen is locked

id: BB-TG-028
family: TG
status: OBSERVED
date: 2026-12-29
signature: a capture repeats an old frame; `bb_output_state` says `rows=0 px=0`
source: `gpui::HeadlessAppContext`, `gpui_platform::current_headless_renderer` (gpui at the pinned revision)
observed: BB-BUG-110 readback; a terminal window covered the app, later the screen was locked
links: fix=no lesson=no evidence=no toolgap=none

## Gap

A covered window or a locked screen paints no frame (BB-TG-005, BB-TG-010),
and a capture does not say so: it shows an old state that looks real.

## Workaround

1. Before each capture read the window list, front to back
   (`CGWindowListCopyWindowInfo`). Keep the picture only when no other
   window lies over the app's.
2. Else draw the real view off screen: a window test on
   `HeadlessAppContext::with_platform(text, assets, current_headless_renderer)`
   with `gpui_apple::AppleTextSystem` for the text, then
   `capture_screenshot`. It needs `gpui_platform` with `test-support` and
   `gpui_apple` as dev-dependencies: keep that test out of the commit.

The off-screen picture found a Settings switch below the window's edge that
no test had caught (BB-BUG-110). It proves the drawing, not the window
server or a real mouse: repeat the check on the real app once unlocked.
