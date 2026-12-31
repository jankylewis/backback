# BB-BUG-112 — A failed build said Build succeeded

id: BB-BUG-112
family: UIX
status: FIXED
date: 2026-12-31
signature: Build succeeded: 0 warnings, after a build that ended with an error
source: found by a mutation of the Build Solution test (BB-FEAT-130), 2026-12-31
observed: a solution file that is no solution, or an error with no line number, read as "Build succeeded"
cause: the exit code of `dotnet build` was never read, and only errors with a line and column were parsed
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Build a solution whose package feed answers 401, or whose `.slnx` is broken:
MSBuild prints `<file> : error <code>: ...` with no line, and the status said
"Build succeeded".
