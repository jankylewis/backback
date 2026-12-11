# BB-BUG-103 — C# was off on the first launch after an install

id: BB-BUG-103
family: SYS
status: FIXED
date: 2026-12-11
signature: status bar `No C# project here` on a C# solution (NMC, `_NmcTx.slnx`) on the first launch after an install; no C# server, Tests or Debug; the next launch shows `C# · Loading n/10 projects`
source: headmate report 2026-12-11 (two screenshots, same folder, first and second launch)
source: `bb_crates/shell/desktop/src/app/bb_launch/open/langs/bb_early.rs` (`finish`)
observed: `finish` built `Langs::new(ticks, found.found)` and never read `Detection.complete`; `detect_until` stops at `DETECT_BUDGET` (400 ms)
cause: on a cold disk the walk ran out its budget before the first C# file; the cut walk's empty set was taken as "the folder holds no C#", so C# was ticked but not active
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Install, then open a large C# solution as the first launch. The cold-disk
timing itself was not reproduced (it needs a purged disk cache); a zero
budget walk gives the same cut walk in the test.
