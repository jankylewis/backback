# BB-BUG-114 — A hover in an async lambda showed the type, not the value

id: BB-BUG-114
family: DBG
status: FIXED
date: 2027-01-02
signature: paused in an async lambda that uses a local, a hover on a member of the class shows its type and no value
source: headmate, screenshot, 2027-01-02
observed: `Kept.Name` on hover shows the property and its type only; the same hover in a plain async method shows the value
cause: netcoredbg took the compiler's closure class for `this` in an async lambda that captures locals, so no member of the real class was found
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Debug a test, pause inside `async () => ...` that captures a local, hover a
property of the test class or its base class.

## Family

Sync lambdas and plain async methods were right. Nested lambdas, a generic
class, a static method, a struct and an iterator were checked with both
debuggers: the new one is better or the same in each. Not fixed: an inherited
static member still shows no value, as before.
