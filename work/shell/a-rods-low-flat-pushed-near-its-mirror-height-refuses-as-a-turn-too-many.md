---
id: a-rods-low-flat-pushed-near-its-mirror-height-refuses-as-a-turn-too-many
kind: issue
title: A flat low on a plain rod, pushed out to near its mirror height, refuses as an arc of more than a turn
status: open
opened: 2026-12-28
priority: P2
---

Found by PR 12060's survey of rod joints, and no matter of the joint: a plain
rod of radius 1 along `z`, cut flat at `y = -0.8`, and the flat pushed out in
one move (`topo::replace_faces_offset`, `f64`, ε = 1e-9).

| the flat pushed from -0.8 to | answer |
|---|---|
| -0.75 to 0.65, in steps of 0.05 | accepted |
| 0.70 | `Op`, `StatedInterval { refused: Winding(Exceeded) }` |
| 0.75 | `Op`, `StatedInterval { refused: Forward(..) }`, decided negative |
| 0.80 to 0.95 | accepted |

From -0.6 and from -0.3 every height to 0.95 is accepted, and so are two pushes
whose sum is 1.5. Radii of 0.3, 0.5 and 0.8 refuse at the same share of the
radius. The edge refused is the arc on the rod's end cap, a `Curve3::Circle`
from 0.927 to 2.214, each of whose ends should go 1.70 along it.

**Not traced.** The interval refused is one of the wrong turn, or of the
circle's other meeting with the moved plane, so the place to look is how
`crates/topo/src/replace_face.rs` chooses between a circle's two roots
(`solve_corners`). The attach door caught it each time, so no wrong body was
seen; whether one can be made was not looked into.
