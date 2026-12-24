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

**Still refused, for two other causes:**

- `UnrecordedContact EdgeFaceOverlap`: the square's two edges lie in the
  rod's wall, over `z` 0.5 to 0.8 and 1.2 to 1.81, and the operation records
  only an end of each.
- Then `SelfContactUnread VertexCurvedFace`, the top corner on the wall
  (`the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid`).
