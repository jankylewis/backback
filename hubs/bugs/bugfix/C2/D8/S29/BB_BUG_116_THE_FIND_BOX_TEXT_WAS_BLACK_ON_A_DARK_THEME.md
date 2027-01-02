# BB-BUG-116 — fix

id: BB-BUG-116
family: UIX
status: FIXED
source: branch `fix/debug-hover-usages`

## Change and proof

`settings::root` takes the theme and sets the text colour and background, so
no window can be made without them. Test over all themes:
`every_window_root_gives_its_text_the_theme_colour`.

## Lesson

A colour test on the theme table does not show what is drawn: look at a
picture of each popup in a dark and a light theme.
