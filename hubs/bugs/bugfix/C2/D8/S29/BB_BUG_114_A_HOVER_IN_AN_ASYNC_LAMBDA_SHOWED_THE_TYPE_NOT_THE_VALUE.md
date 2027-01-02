# BB-BUG-114 — fix

id: BB-BUG-114
family: DBG
status: FIXED
source: branch `local-setnext` of the local netcoredbg checkout, commit `66fd091` (not upstream)

## Change and proof

`FindThisProxyFieldValue` follows the closure one step more to the real
`this`, and `WalkGeneratedClassFields` lists the closure's variables. A new
case in netcoredbg's `VSCodeTestAsyncLambdaEvaluate` fails with the old
debugger and passes with the new; 7 of 7 chosen suites pass (not its whole
suite). The installed copy answers `Kept.Name` with its value. backback's
own code did not change.

## Lesson

A debugger test needs each kind of method body the compiler rewrites: a
lambda, an async method, and both at once.
