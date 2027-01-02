---
id: a-ball-united-from-its-halves-keeps-the-cuts-rim
kind: issue
title: A ball put together from its two halves keeps the cut's rim where the cut crossed its seam
status: open
opened: 2026-12-28
priority: P2
---

## What

The unit ball poled on y or on z, cut by the plane x = c into two halves whose
union builds at the ball's volume. Measured 2026-12-28 on main at 17b15543f9c,
at ε 1e-9; the counts are of faces, edges and vertices, and the ball's own are
1, 1 and 2:

| c | union |
|---|---|
| −0.4 | 1, 1, 2 |
| 0 | 2, 2, 2 |
| 0.3 and 0.5 | 2, 4, 4 |

It is the same in either order and on either pole. The rim is left as edges
between two faces on one sphere.

The bodies that keep it go on working: less, united with and met with a block,
and less one of their own halves, all build at the right volume. Those that
hold the rim still carry its extra faces.

## Where

`crates/topo/src/merge_faces.rs`, which skips the run as `PeriodClosure`, by two
exits:

- **c = 0**, the cut through both poles: the last edge of the rim is a strut,
  and a curved face prunes none there (`StrutRefusal::Curved`, in the loop over
  the run's duplicate edges).
- **c = 0.3 and 0.5**, the cut across the ball's seam: `curved_outline_ring`
  finds no slot for the outline. The union holds the seam's two end pieces, from
  a pole to the rim, and not its middle, since the smaller half's round face is
  bounded by the rim alone. With the rim gone the sphere's face would have no
  outline.

## Done when

The union of the halves is the ball's one face, edge and two vertices at each
cut, or the skip names a row that says why not. The second exit needs the
seam's middle drawn again; PR 11417 merges the last rim edge of an island on a
curved face and may reach the first.
