# BB-BUG-109 — fix

id: BB-BUG-109
family: UIX
status: FIXED
source: branch `feat/build-progress`

## Change and proof

The workspace window opens with `app_owns_titlebar_drag: true`
(`bb_window::options`): backback draws, drags and zooms its own title bar,
so `AppKit` no longer zooms on a double click there; the bar's own double
click zoom stays, and the arrows stop it. Test
`the_workspace_window_owns_its_title_bar_clicks`; the old option went red.
A native double click is not scriptable: the headmate's use is the readback.

## Lesson

A custom title bar must tell the platform it owns the bar's clicks, or the
platform's own gestures run under the app's buttons.
