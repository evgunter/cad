---
id: clicking-a-profile-segment-does-not-open-its-step
kind: issue
title: clicking a segment of a profile in the viewport should take you to that step's row in the path editor
status: closed
opened: 2026-12-10
priority: P1
cost: M
refs: [focus-per-segment-is-no-longer-blocked-on-a-guess]
branch: ux/profile-rows
closed: 2026-12-14
pr: 9161
---

## Request (Ev, in chat, 2026-12-10)

"It'd be cool if clicking on a segment of a profile in the viewer
took you to the corresponding line in the path."

## Today

Clicking a drawn segment of a selected profile (`vclick` on the
square's side) selects the profile as a whole, and the Properties pane
does not move or mark a row. The editor's rows carry no number in the
viewport either, so the author matches rows to segments by reading
coordinates.

## What exists to build on

`ProfileEdgeRef` is keyed by `StepId`, which is the step-to-segment
correspondence: `work/chrome/focus-per-segment-is-no-longer-blocked-on-a-guess.md`
records that `marks::focus` can now mark per segment. The same key
runs the other way: a pick on a profile edge resolves to its step,
the editor scrolls to that row and focuses its first field, and the
segment is lit while the row has focus (and hovering a row lights its
segment).
