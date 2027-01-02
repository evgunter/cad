---
id: a-rings-second-seam-is-cut-as-a-half-plane-through-the-axis
kind: issue
title: A fillet that crosses a ring's parallel seam is refused, because the carve takes every seam to lie in a half-plane through the axis
status: open
priority: P1
cost: E
opened: 2026-12-28
refs: [a-mugs-handle-cannot-be-filleted-where-it-meets-the-cup, 10424]
---

The last thing between a mug's handle and its fillet, once the carve
(PR 10424) lets a ring torus through its list of walls (`served`,
`crates/sweep/src/blend/grown.rs`).

A ring torus has two seams. One is a circle of the tube, in a half-plane
through the axis, as a cylinder's or a cone's is. The other is a parallel,
a circle round the axis. An edge round the tube, which is how a handle
meets anything, crosses the second and not the first. `half_plane`
(`crates/sweep/src/blend/fitted.rs`, on `canal/carve`) builds the
half-plane through the axis whatever the seam is. So the mug refuses
`UnsupportedChain` ("a support's seam does not cross the band's edge on it
exactly once"), and a ring standing in a slab refuses `Unfitted` with
`SpineLost`, which blames the tolerance.

## What was tried

In a merge of `canal/carve` and `canal/band-edge-kinds`, with the cone and
the torus let through `served`, and `half_plane` given the seam's own
plane where it is a parallel: the plane square to the axis at the seam's
height, and the half of it on the crossing's side of the tube's centre
circle. The ring's normals along that seam lie in that plane, so the
ball's centre is in it where its contact is on the seam.

Then these were filleted at ε = 1e-6 and 1e-9, each valid at every tier
and measured:

- a cylinder of 40 mm united with a ring of 25 mm and 5 mm at (40, 0, 45),
  on either rim with a ball of 1 mm, on both at once with 1, 2 and 4 mm,
  and with the cup hollowed before the fillet and after it. Each single
  rim, and both at 1 and 2 mm, at 1.37e-12 as well;
- a ring standing in a slab.

The single rims, the cup hollowed first and the slab were meshed too, at
1e-9, and close.

A hole across a cone and a branch on one need no such change, only the
list.
