---
id: a-points-distance-from-a-circle-is-spelled-by-hand-at-four-readers
kind: issue
title: Four readers spell a point's distance from a circle by hand beside Curve3::clearance and Curve3::on_carrier
status: closed
opened: 2026-12-25
priority: P1
cost: M
refs: [point-to-carrier-distance-is-spelled-seven-times]
branch: honeone/circle-distance
closed: 2026-12-25
pr: 11006
---


Cut from `point-to-carrier-distance-is-spelled-seven-times` at its re-read on 2026-12-25.

The distance of a point from a full circle, `√((ρ − r)² + h²)`, has a home in `geom` (`Curve3::clearance`), and so has the decision that a point is on the circle (`Curve3::on_carrier`). Four readers spell the distance in place:

- `junction_end_held` (`crates/topo/src/boolean/reduce.rs`), decided as `JunctionRead::OnRim`;
- `rim_wedge`'s `on_rim` (`crates/topo/src/`);
- `locus_gap` (`crates/topo/src/validate.rs`), its circle arm;
- `is_the_circle` (`crates/geom-brep/src/curve_face/end_root.rs`), decided as `EndRootRead::RimCarrier` at three samples. Its question is whether two circles are one, so `geom_core::Circles` may be the home instead.

Each reads the home, with an agreement test (`work/honeone/program.md`). A verdict may move where the home's spelling of `ρ − r` is tighter than the site's over a box on the radius.

## What each asks, and reads (2026-12-25)

- `on_rim` and `junction_end_held` ask whether a point is on the rim's circle. `on_rim` reads `Curve3::on_carrier`, and `junction_end_held` reads `on_rim`.
- `locus_gap`'s two callers in check 9 ask the same of an edge's carrier. They read `on_carrier`, and `locus_gap` is deleted. A line's arm goes with the circle's.
- `is_the_circle` is deleted. Its caller, `junction_end_boundary_clear`, asks whether an edge of the face is the rim's, and reads `rim_wedge::circle_is_rim`, the ladder the glue found the rim by (its reading to second order, with the pair the other way round). `geom_core::Circles` compares coplanar circles and has no tilt.

`on_carrier` used to decide On on the foot's gap alone. On a circle over a box that gap goes through an angle and back, and was undecided where the distance is shown zero, so on a line and a circle, where the foot is the nearest point, it now reads On off the exact distance too, over an enclosure of the gap that reaches the zero (`Indeterminate::encloses_a_zero`). The verdicts that moved are in the PR.

A fifth reader, `Places::passes` (`crates/topo/src/region.rs`), was written on 2026-12-24 with `locus_gap`'s two arms, and reads `on_carrier` too.
