---
id: the-drive-reads-a-twelve-digit-decimal-fraction-as-a-node-tag
kind: issue
title: the drive panics with 'a tag painted outside any hover' on a value such as -0.773502691896 mm, because a fraction of twelve digits reads as a node's tag
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

The drive stops the whole run with

```text
a tag painted outside any hover (GUI-DESIGN G4): [
    "-0.773502691896 mm",
]
```

(`crates/viewer/src/app/drive.rs:373`). The value is a new `line to`
step's default x, placed off a corner typed as `-5 mm / cos(30 deg)`.
`spells_a_tag`'s last test (`drive.rs:500`, "Twelve hex digits
standing as a word") takes `773502691896` for a node's tag: every digit
is a hex digit and the `.` before it is not a word character. Any value
shown with a twelve-digit fraction (the profile editor shows up to twelve
significant figures in an open field) stops a drive, so a scripted run
cannot type the corners of a regular polygon as expressions.

Script: a path loop, `start at` x `5 mm / cos(30 deg)`, then
`Add step` with x `2.5 mm / cos(30 deg)` y `5 mm`, `-2.5 mm / cos(30 deg)`
`5 mm`, `-5 mm / cos(30 deg)` `0 mm`, then `click "Add step"`.

A digit run with a `.` or a digit directly before it, or a unit after
it, is a number, not a tag; the test could require a tag's run to stand
where a decimal fraction cannot.

Filed by the daily UX drive.
