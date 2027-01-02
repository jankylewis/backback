# BB-BUG-115 — Debug covered the results of Find Usages

id: BB-BUG-115
family: UIX
status: FIXED
date: 2027-01-02
signature: Find Usages while debugging changes nothing on screen
source: headmate, screenshots, 2027-01-02
observed: while a debug session lives, Find Usages, Problems, build errors and Find in Files results never show
cause: the bottom panel drew Debug before every result, whichever was asked for last
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Start a debug session, pause, put the caret on a name and choose Find Usages.

## Family

Every list in the bottom panel had it: references, Problems, callers, build
errors, Find in Files.
