---
id: a-point-touch-close-to-the-end-of-the-face-refuses
kind: issue
title: A spline wall that touches a plane face at a point close to that face's end refuses every operation
status: open
opened: 2026-12-29
priority: P2
---

A round barrel (a loft through circles of radius 1, 1.4 and 1 at `z` 0, 1, 2)
stands on the upright face of a slab, turned 30° round it, and touches it at
one point. The slab ends beside that point, where its upright edge stands `rise`
off the barrel's wall: 3.3 ε, or 15 ε, which is 0.2 mm along the face at ε 1e-9.
Every operation refuses, in both orders:

| `rise` | refusal |
|---|---|
| 3.3 ε | `SplineCrossingUnsettled`: the slab's edge against the wall, in the band |
| 15 ε | `FallbackExtentUnsupported`: the slab's face and the wall have near-tangent carriers, and nothing crossed |

At 3.3 ε a refusal is right. At 15 ε the edge is past the band and the two solids
meet at the one point, so the union could be built with the touch's record, as
it is where the slab runs on. At 15 ε too the edge's reading refused before it
could tell a small gap (`crates/geom-brep/src/curve_face/spline_face/apart.rs`),
so no operation that built now refuses.

The point-touch door declines the pose by its rule
(`crates/topo/src/boolean/point_touch.rs`, "The near band"): it glues where the
disc in which the two carriers can stand within the band of each other lies
inside the face. The disc is `2√(2rm)` across its radius, 0.5 mm here, and the
slab ends 0.2 mm from the touch. The edge there is the one that could be in the
band, and it is now read to be past it.

**How close is close.** The disc's radius is `2√(2rm) + m`, with `m` 20 ε. By
that formula, and not measured:

| the wall's radius | ε 1e-6 | ε 1e-9 | ε 1.37e-12 |
|---|---|---|---|
| 1.4 m | 15 mm | 0.47 mm | 0.018 mm |
| 10 mm | 1.3 mm | 0.04 mm | 0.0015 mm |

So at 1e-9 the end has to be within a few thousandths of the wall's radius,
which is why this is P2. At 1e-6 it is an eighth of the radius of a 10 mm part,
an ordinary pose.

The poses are `a_face_that_ends_inside_the_near_arc_is_not_glued`'s in
`crates/sweep/tests/a_barrel_standing_on_a_slanted_plane.rs`.

## Done when

The 15 ε pose builds with the touch on record: a disc that reaches an edge
which is itself read clear of the other carrier is no reason to decline.
