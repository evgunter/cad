---
id: a-points-distance-from-a-circle-is-spelled-by-hand-at-four-readers
kind: issue
title: Four readers spell a point's distance from a circle by hand beside Curve3::clearance and Curve3::on_carrier
status: review
opened: 2026-12-25
priority: P1
cost: M
refs: [point-to-carrier-distance-is-spelled-seven-times]
branch: honeone/circle-distance
pr: 11006
---


Cut from `point-to-carrier-distance-is-spelled-seven-times` at its re-read on 2026-12-25.

The distance of a point from a full circle, `√((ρ − r)² + h²)`, has a home in `geom` (`Curve3::clearance`), and so has the decision that a point is on the circle (`Curve3::on_carrier`). Four readers spell the distance in place:

- `junction_end_held` (`crates/topo/src/boolean/reduce.rs`), decided as `JunctionRead::OnRim`;
- `rim_wedge`'s `on_rim` (`crates/topo/src/`);
- `locus_gap` (`crates/topo/src/validate.rs`), its circle arm;
- `is_the_circle` (`crates/geom-brep/src/curve_face/end_root.rs`), decided as `EndRootRead::RimCarrier` at three samples. Its question is whether two circles are one, so `geom_core::Circles` may be the home instead.

Each reads the home, with an agreement test (`work/honeone/program.md`). A verdict may move where the home's spelling of `ρ − r` is tighter than the site's over a box on the radius.
