# BBEOD46 readback — Find count and navigation

Date: 2026-11-29. Branch `bbeod-46-find-count` worktree debug app.

## Scratch setup

An `A.cs` scratch file held four `needle` occurrences across two lines.
The app opened the file with `--no-write` and `BB_KEYS`, using a Dock-like
minimal environment. The installed app reported master `f8c989a`, before
this branch; its post-merge feature readback remains for the matemaster.

## Observed

| Step | Served state |
|---|---|
| Cmd+F, type `needle`, `state` | Find in File box held `needle`; editor selection ended at line 1, column 7 |
| Enter, `state` | Selection ended at line 1, column 14 |
| Shift+Enter, `state` | Selection returned to line 1, column 7 |
| Esc, Cmd+Shift+F, type `needle`, Enter, `state` | Find in Files panel reported 2 results in 1 file; rows were `A.cs:1` and `A.cs:2` |

The live state output does not expose the rendered `1/4` label or project
button clicks. The GPUI window tests assert visible counts and both button
paths; the worktree readback proves the key-driven in-file selection and
served project result count. Installed-app visual verification is pending
the matemaster's merge and install.
