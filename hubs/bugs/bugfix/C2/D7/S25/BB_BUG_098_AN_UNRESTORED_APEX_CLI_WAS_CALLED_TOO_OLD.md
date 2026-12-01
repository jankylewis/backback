# BB-BUG-098 — fix

id: BB-BUG-098
family: TST
status: FIXED
source: branch `bbeod-47-apex-not-restored`

## Change and proof

A failed Apex list now picks its hint from the output. When the .NET host
says `dotnet tool restore`, the hint says the Apex CLI of the workspace is
not installed and names both ways out: run `dotnet tool restore` in the
workspace folder, or remove the `apexTestkit.*` keys. Any other failure keeps
the IDE-mode hint of BB-BUG-061.
`a_list_by_an_apex_cli_that_is_not_restored_says_to_restore_it` was red on
the old code (the detail ended with the IDE-mode hint) and passes now.

## Lesson

A hint that follows every failure of one call is a guess. Pick the hint from
what the failed process printed, and keep one test per cause.
