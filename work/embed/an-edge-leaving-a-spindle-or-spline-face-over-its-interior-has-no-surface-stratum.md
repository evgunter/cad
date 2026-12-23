---
id: an-edge-leaving-a-spindle-or-spline-face-over-its-interior-has-no-surface-stratum
kind: issue
title: An edge that leaves a spindle sheet's or a spline's face over its interior has no surface stratum, so its head stops at the vertex's reach
status: open
opened: 2026-12-23
priority: P1
cost: H
---

Found while mending `a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point`, read in the code and not measured on a body.

**What happens.** The head's surface stratum (`within_by_surface`, `crates/topo/src/clearance/part_distance.rs`) first asks a piece's greatest distance to the carrier (`farthest_from_carrier`), which reads the carrier's signed forms. `signed_forms` has none for a spindle sheet, a spline or a fitted surface, so the stratum answers no there. The placement behind it stands down as well: `carrier_distance::reach` (`crates/geom-brep/src/curve_face/carrier_distance.rs`) has no reach for any of the three, so `cuts_in_one_piece` (`crates/topo/src/cell_region.rs`) is false.

**The witness.** An edge leaving such a face from a vertex over its interior at sine 0.5: only the vertex's stratum and the reading about the middle are left, so the head stops at a chord near the level, 1.1e-8, about 5.5e-9 off the face and inside the band. A valid body of that shape is refused once the rest ask is wired. The torus read the same way measured exactly this.

**What would mend it.**
- **A spindle sheet**: its distance is closed (`geom::sheet_distance`), and its cut by a ball that stays off the axis is one piece by the argument a ring torus has. Its point door leaves a point near the axis unread.
- **A spline**: a bound on the distance from above from a foot search, and a reach local to the piece from the net's curvature. This is the longer half.
