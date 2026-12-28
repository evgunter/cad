---
id: a-wall-pierced-twice-reads-its-sides-on-the-gate-and-stops-behind-them
kind: issue
title: A square on a rod's wall touches it at four points whose sides read, and the gate still refuses the body twice
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`sweep::all`'s `a_pierce_held_in_a_curved_face::a_wall_the_ruling_pierces_twice_builds_in_every_op_and_order`
on `embedgate/gate`: a rod and a square turned by 0.5, the square's edge on
the rod's wall. They touch at four points of one ruling, `(1.851, 1.192)`.
`z = 0.5` is the one the gate names `Curved(Unreadable)`: there the rod's rim
crosses the square's edge, inside both, and no line edge held inside carried
its vertex. `TangentFan::Edge` now does.

With that reading in a prototype (f64, ε 1e-9, 2026-12-23), the 12 readings
that the test reached all rested:

| z | readings | where |
|---|---|---|
| 0.5 | 4 | the rod's rim across the square's edge |
| 0.8 | 2 | the top end of the square's edge from 0.5 |
| 1.2 | 2 | the bottom end of the square's edge to 1.81 |
| 1.81 | 4 | the square's top corner |

Whether the other three points read without it was not measured.

**Then refused for two other causes** (2026-12-23): `UnrecordedContact`,
`EdgeFaceOverlap`, for the square's two edges in the rod's wall, over `z` 0.5
to 0.8 and 1.2 to 1.81, which the operation recorded by one end each; and
`SelfContactUnread`, `VertexCurvedFace`, for the top corner on the wall.

## 2026-12-24: one cause left on this body

On the gate at `fa3f7670352` with PR 10376 (`f84992465a`) and PR 10301, at
ε 1e-9, the first body that fails (turn 0.5, the union of the pair and the
slab, held operand first) has one finding: `SelfContactUnread`,
`EdgeFaceOffPlanes`, a line edge on a face that is no plane, from the shape
the square's edge in the rod's wall. No tie reading takes a line on a curved
wall (`census::ties::one_overlap`): "An edge along a cylinder's ruling" in
`the-gate-has-no-tie-reading-for-an-edge-on-a-face-inside-a-solid`. The test
stops there, so what the other turns, operations and orders do is not known.
