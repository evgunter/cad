---
id: a-brick-on-a-cut-lofts-face-refuses-its-carry-at-the-rim
kind: issue
title: Main regressed: a brick standing on a cut loft's face refuses CarryRefused DivisionUnread at the loft's own rim
status: closed
branch: sectarms/a-spline-end-on-a-plane-is-met
pr: 10867
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: E
---

## What

Since PR 10618 (merge `f015859ae7`, program REACHHOLD), a union that built
refuses:

`CarryRefused { row: Found, refusal: DivisionUnread { record: 2, cell: Face(..) } }`

A loft of half-widths, or radii, 1, 1.4 and 1 (degree 2) is kept at
x ≤ 0.3, and a brick x 0.3..1.3, y 0.5..2, z 0.5..1.5 stands on its cut
face, over a part of the face's rim. No test on main united such a pair, so
nothing went red.

## Why

A division's reader asks whether a section edge is a copy of another edge
between the same two points, by whether the two run one path
(`crates/topo/src/boolean/ops.rs`, `Interior::is_copy`). Here the two are
the loft's rim, a spline, and the chord that the join minted along it, on
the two sides of the null face. They were fitted apart, with about 320 and
175 spans. The census looks for the points where two curves meet, and two
that run together all the way spend its budget (`Exhausted`).

## The cure

The join records each chord it mints along an operand's own edge
(`join::Connected::along`), and the carry reads that record for an edge the
op dropped. `is_copy` now reads it too, before any curve. A pair it says
nothing of is measured as before, and refuses as before where that does not
settle.

## Two crossing lofts met it too (2026-12-26)

`two-crossing-lofts-refuse-every-boolean` has intersections of lofts on one
plane that refused `CarryRefused { DivisionUnread }`, on a build from before
this cure. With 6a3334e939f merged into that build, which also steps past
their earlier stop by a scratch patch, all three intersect at ε 1e-9:

| pose | without the join's record | with it |
|---|---|---|
| two cylinders, radii 1 and 0.7, height 2 | `DivisionUnread { record: 4 }` | 1.69997057 (closed form 1.69997057) |
| the second 1.5 high | `DivisionUnread { record: 2 }` | 1.27497792 (closed form 1.27497792) |
| two barrels | `DivisionUnread { record: 4 }` | 3.56491671, not checked against a closed form |

The left column is the same build with `is_copy` told not to read
`Connected::along`. On main these poses still stop earlier, so no test holds
them until that stop is cured. The barrels' union gets past the carry and ends
in `ResultInvalid` (`RowInterval` and `MapResidual` on four half-edges), which
is not traced.
