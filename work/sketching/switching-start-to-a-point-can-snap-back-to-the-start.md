---
id: switching-start-to-a-point-can-snap-back-to-the-start
kind: issue
title: Switching an end from the start to a point can do nothing
status: open
priority: P3
cost: E
opened: 2026-12-26
---

On a square's last side, a line to the start, choosing "point" as its end can
leave the row as it was. The fresh point is placed a quarter turn off the leg
before, which is where the start is, and `Site::place`
(`crates/viewer/src/sketch.rs`) writes a point that lands on the start as
`Target::Start` (`Placing::snap`). So the switch is undone in the same frame,
and the person sees nothing happen.

Snapping is meant for a new leg, which closes the loop when it comes home. A
person who chose a point has said which form they want. Found in the review of
PR 11420; it is the same on main before that PR.
