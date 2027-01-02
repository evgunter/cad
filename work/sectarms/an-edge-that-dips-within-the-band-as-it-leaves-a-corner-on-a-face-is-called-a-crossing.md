---
id: an-edge-that-dips-within-the-band-as-it-leaves-a-corner-on-a-face-is-called-a-crossing
kind: issue
title: "Tier 3′ calls a corner that touches a face a crossing where an edge leaves it a hair into the face's plane and turns back within the band"
status: open
opened: 2026-12-29
priority: P2
cost: M
---

The body is the union of a brick with the upper part of a loft. The loft is
square, corner-on, half diagonals 1.1, 1.4, 1.1, 1.41, 1.1 (v-degree 2), cut
level at its lower bulge. The brick's near face is the plane of that bulge,
0.3 ε off. So the upper part's corner stands on the face, its corner edge
starts there tangent to the face, and further up it crosses the face. The
union is one solid that touches itself at the corner. Its volume is right.

`validate_pseudomanifold` on the operation's own records, at ε 1e-9, by where
the loft is cut:

| cut, against the bulge | tier 3′ |
|---|---|
| 1e-7, 3e-6 and 2e-5 above it | clear |
| at it | `BoundaryCrossesItselfUndecided`, `InBand` |
| 1e-7 below it | `BoundaryCrossesItself` |

Cut below the bulge, the edge goes into the plane for the first 1e-7 and comes
back, about 1e-14 deep. That is a touch to the band. By reading: the corner's
link takes each edge's direction at the corner and nothing of how the edge
goes on, and the direction does point into the plane.

It refuses a sound body and passes no bad one here. `censusread`'s
`a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing` has
the same verdict from another cause: there the edge's end slope is off its true
direction.

`crates/sweep/tests/a_corner_edge_touching_a_plane.rs` pins the clear pose
(`an_edge_that_starts_at_its_touch_and_then_crosses_is_cut`).

Done: all five cuts read clear, and an edge that goes in past the band is still
a crossing.
