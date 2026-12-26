---
id: an-arcs-near-extent-is-spelled-beside-the-circles-clearance
kind: issue
title: The blend's arc_distance spells a circle's clearance by hand, beside Curve3::clearance and Curve3::distance_within
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by the sweep of `a-points-distance-from-a-circle-is-spelled-by-hand-at-four-readers`, read and not measured.

`arc_distance` (`crates/sweep/src/blend/surgery.rs`) answers how near and how far an arc comes to a point. Its `whole_near` is `√(h² + (ρ − r)²)` off the circle's stored centre, which is `Curve3::clearance` on a circle, and its `near` is that value where the arc holds the point's foot and the nearer end's distance where it does not, which is `Curve3::distance_within`. The far extent has no home in `geom`.

The two do not only repeat a formula: which side a foot at the arc's end is read on is `arc_misses` here and the span rule of `distance_within` there, so the two can part over a box. The near half reads `distance_within` (`docs/DESIGN.md`, `[one-way.readings]`), with an agreement test; the far half stays, or gets a reading beside it. `geom::cover`'s `Core::offset` has the same form and is a bound on a cover, not a reading.
