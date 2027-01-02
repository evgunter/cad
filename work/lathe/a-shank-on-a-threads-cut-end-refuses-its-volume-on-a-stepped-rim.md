---
id: a-shank-on-a-threads-cut-end-refuses-its-volume-on-a-stepped-rim
kind: issue
title: A shank on a thread's cut end refuses its volume: the rim's two pieces state one row a rounding apart
status: closed
opened: 2027-01-02
priority: P1
cost: E
closed: 2027-01-02
---


An M6 thread of two turns, cut square to length, with a bar of 2.8 mm standing on
the cut end: the union refuses its volume, a NURBS-face side's pieces on
different chart lines.

| hand, pose, cut at | 1e-9 | 1.37e-12 |
|---|---|---|
| right, upright, 0.9 of a turn | builds | refuses |
| right, upright, 1 | builds | builds |
| left, leaning, 0.9 | builds | builds |
| left, leaning, 1 | refuses | refuses |

**Not a regression.** The table is the same at PR 11775's first parent
(`11119de2ea3`) and on main `6d0f176729`, and is not the cause that PR 12445
mended. At 1e-6 a thin shank on a thread refuses earlier, undecided.

**Cause.** A plane square to the axis meets a screw's wall in the row at the
plane's height, which is worked out from the plane (`Standing::plane`,
`crates/geom-brep/src/screw_stand.rs`). The bar's end plane is the cut's, read
from another body, so its row is a rounding off. The bar covers a part of the
wall's rim, which is stated at its row, and the rest keeps the cut's.

## Closed

Rows of a wall that come to one vertex are one row, so a new edge that continues
one takes the value that the old edges there state (`state_one_row_a_side`,
`crates/topo/src/describe.rs`).
