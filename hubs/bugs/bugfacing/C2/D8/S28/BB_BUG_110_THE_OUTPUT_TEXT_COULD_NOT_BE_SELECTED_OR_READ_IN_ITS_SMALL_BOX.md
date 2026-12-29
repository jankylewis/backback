# BB-BUG-110 — The output text could not be selected, or read in its small box

id: BB-BUG-110
family: UIX
status: FIXED
date: 2026-12-29
signature: a drag over the test output marks nothing; a failure's lines end at the tool window's edge
source: headmate report 2026-12-29, two screenshots
observed: a failed test's message, stack and log in a box as wide as the tool window; no text could be marked or copied
cause: the box drew each line as a plain element with no selection, inside the Tests panel, so it was never wider than it
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Run a test that fails, then drag over its message in the Output box: nothing
is marked and Cmd+C copies nothing. Open in tab was the only way to copy it
(BB-BUG-102 made the box taller and scroll sideways, not wider).
