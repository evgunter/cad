---
id: a-plane-exactly-at-a-corner-edges-touch-refuses-where-the-edge-crosses-it-too
kind: issue
title: A plane exactly at a loft's corner-edge touch refuses its wall's section where the same edge crosses the plane further on
status: open
opened: 2026-12-29
priority: P2
cost: M
---

A square loft set corner-on, half diagonals 1.1, 1.4, 1.1, 1.41, 1.1 a unit
apart up z (v-degree 2), and a brick whose near face is the plane of the lower
bulge (x = 1.4087…), z ∈ [0.5, 3.5]. The corner edge touches the plane at the
lower bulge and goes about 1 cm through it at the upper one.

With the plane at 0.05, 0.3 and 0.6 ε either side of the bulge, the union, the
difference and the intersection build with the right volumes and read clear at
rest, at ε 1e-9, 1e-6 and 1.37e-12. With the plane at the bulge itself all
three refuse at each ε, `GermSectionUnbuilt`:

- `Unaccounted`, at 1e-9 and 1.37e-12: "exhaustiveness inconclusive on the
  chart lane", a cell at the refinement floor;
- `Pinched { BoundaryRead::Crossing }`, at 1e-6.

By reading: the wall's section with the plane is asked for because of the
crossing, and at that pose it also holds the touch, a single point on the
wall's border, which the search neither excludes nor accounts for. The
Boolean has that point on record already.

`crates/sweep/tests/a_corner_edge_touching_a_plane.rs` pins both
(`an_edge_that_touches_a_face_and_then_crosses_it_is_cut`,
`a_plane_exactly_at_the_touch_refuses_beside_a_crossing`).

Done: the exact pose builds as its neighbours do, at three ε.

See also
[the waist's pinched section](a-lofts-corner-edge-touching-a-plane-at-its-waist-refuses-its-pinched-section.md),
where the point joins two curves.
