---
id: a-rods-low-flat-pushed-near-its-mirror-height-refuses-as-a-turn-too-many
kind: issue
title: A flat low on a plain rod, pushed out to near its mirror height, refuses as an arc of more than a turn
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P1
pr: 12060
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

**It was wider than this.** The review of PR 12060 found that a flat near the
rod's top, moved in, refuses too, with an edge that reads as 10 to 42 m
backwards. That is an everyday flat and an ordinary move, so the row was P1.

**Cause.** `analytic_root` (`crates/topo/src/offset_derive.rs`) polishes the
circle's root by Newton steps. Where the circle hardly slopes against the moved
plane, near its top or foot, a step is long and lands whole turns from the root
beside the corner. The point was right and its parameter was not, so the
attach door refused the interval and no wrong body was made.

**Mend.** The root is given in the turn nearest its seed. Rods of radius 1 and
0.5, each from four heights to every fiftieth of the radius, are all served at
the closed volume. The row is
`a_flat_across_a_rod_joint_moves_along_its_loops::a_plain_rods_flat_moves_to_any_height`.
