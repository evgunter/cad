---
id: a-rim-on-a-spline-charts-upper-end-is-refused-as-never-clear-of-the-line-it-leaves
kind: issue
title: A solid on a spline wall cut along a generator is refused at the wall's top rim
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
---

## Finding

**Main refuses valid solids on a spline wall that is cut along a generator, at
the wall's top rim**, since PR 10438 (merge `0a1a4536497`; its parent
`051c24e7fd5` certifies them). `clearance::embedded`, `f64`, ε 1e-9, depth 40,
65,536 pairs:

- `crates/topo/tests/a_station_is_placed_on_its_own_sheet.rs`,
  `a_solid_on_a_wall_that_meets_itself_off_the_face_is_embedded`: the wall
  against the plane that cuts it.
- `crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs`,
  `the_two_faces_of_one_wall_are_embedded_at_their_generators` and
  `a_solid_whose_wall_closes_is_embedded`: the wall's two halves.

Each is `Departure` with nothing spent, at the edge the two faces share. The
three are in the slow set, so that PR's hosted run did not ask them.

## Why

`injective::stands_clear` asks whether a corner's curve gets a band clear of the
corner's straight edge, in metres, and so reads the chart's metric over a box of
the curve's points. The box of a rim has no height, and a spline's jet over such
a box bounds nothing, so it was given a few ulps of it, always upward. A rim on
the **last** value of the knot domain then had its box past the domain, where
the jet bounds nothing either. The gap was never certified, and the corner was
refused at every depth.

The box is now given its height inside the domain. The question and its band are
as they were.

Held by the three tests above, and by
`crates/topo/src/injective/presentation_rows/stands_clear_rows.rs`: a corner at
either end of either axis is read, and a rim that turns back within the band is
refused at each.
