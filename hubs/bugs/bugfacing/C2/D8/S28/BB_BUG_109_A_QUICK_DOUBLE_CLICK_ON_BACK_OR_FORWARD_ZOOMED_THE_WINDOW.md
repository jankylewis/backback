# BB-BUG-109 — A quick double click on back or forward zoomed the window

id: BB-BUG-109
family: UIX
status: FIXED
date: 2026-12-18
signature: two quick clicks on ← or → in the title bar maximize, then restore, the window
source: headmate report 2026-12-18 ("expect it goes back 2 times")
observed: the window zoomed instead of going back or forward twice
cause: the window let `AppKit` own its title bar region, so `AppKit` zoomed on any double click there
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Open two files, click ← twice quickly: the window zooms. backback's own bar
code already kept an arrow's double click from its own zoom (BB-BUG-070).
