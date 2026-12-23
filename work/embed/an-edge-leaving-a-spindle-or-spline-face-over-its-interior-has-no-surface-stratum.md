---
id: an-edge-leaving-a-spindle-or-spline-face-over-its-interior-has-no-surface-stratum
kind: issue
title: An edge that leaves a spindle sheet's or a spline's face over its interior has no surface stratum, so its head stops at the vertex's reach
status: dispatched
opened: 2026-12-23
priority: P1
cost: H
branch: embed/head-on-any-carrier
---

Found while mending `a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point`, read in the code and not measured on a body.

**What happens.** The head's surface stratum (`within_by_surface`, `crates/topo/src/clearance/part_distance.rs`) first asks a piece's greatest distance to the carrier (`farthest_from_carrier`), which reads the carrier's signed forms. `signed_forms` has none for a spindle sheet, a spline or a fitted surface, so the stratum answers no there. The placement behind it stands down as well: `carrier_distance::reach` (`crates/geom-brep/src/curve_face/carrier_distance.rs`) has no reach for any of the three, so `cuts_in_one_piece` (`crates/topo/src/cell_region.rs`) is false.

**The witness.** An edge leaving such a face from a vertex over its interior at sine 0.5: only the vertex's stratum and the reading about the middle are left, so the head stops at a chord near the level, 1.1e-8, about 5.5e-9 off the face and inside the band. A valid body of that shape is refused once the rest ask is wired. The torus read the same way measured exactly this.

**What would mend it.**
- **A spindle sheet**: its distance is closed (`geom::sheet_distance`), and its cut by a ball that stays off the axis is one piece by the argument a ring torus has. Its point door leaves a point near the axis unread.
- **A spline**: a bound on the distance from above from a foot search, and a reach local to the piece from the net's curvature. This is the longer half.

**Review tier: dual, letter H** (EMBED orchestrator, 2026-12-23, before any draw): a head that runs too far drops a rest nobody asks, a silent wrong verdict, and the argument spans every carrier.

## Built (2026-12-23, `embed/head-on-any-carrier`)

A piece of a head is shown within the level of the face by a path of the face's chart beside it, on every carrier (`within_by_path`, `path_beside`, `crates/topo/src/clearance/part_distance.rs`; `FacePath`, `path_on_face`, `crates/topo/src/cell_region.rs`). The path is the image of the segment between two chart places. It is connected on any carrier, its distance from the piece is bounded from above by the mean value of the difference, and it lies in the face where it clears every stop and one of its points is placed in. It replaces the reading by a set of the carrier about the piece, which asked for a closed form and a reach. The readings from below keep that set, since they need every near point of the carrier.

**The rows.** `surface_stratum_rows::a_head_reaches_its_leave_on_each_carrier_…` reads heads on a sphere, a torus and a cone, the apex among the corners, at sines from 1e-6 to 0.85. `crates/topo/src/clearance/path_rows.rs` reads the path's bounds against sampled points on every chart, a spindle sheet's and a collapsed spline's among them, and heads on spline faces: from a twisted wall's corner, past the domain's end, past a trim, over a crease, across a seam, and beside a second sheet.

**No face row for two of them.**
- A spline face touching its collapsed side: the row fixtures mint straight sides on an uncollapsed corner only, so the collapsed chart is held by the bounds row alone. A pinned corner's heads were read in a scratch build with the rest ask wired, and every one against its walls reached its leave.
- A spindle sheet's face: only the bounds row reads its chart.

**What stays short, on the safe side.** No edge of a spline face carries a certified trim error, so its stops are cleared at the band. A steep edge leaving such a face's corner (sine 0.5, 45 degrees off a side) stops at 1.39e-8 of a leave at 2.2e-8: the side's own stratum lets it go while its path is still within the band of that side. The tilted elbow of `pinned_corners_at_the_loft_door` waits on the same error on its caps, whose edges against a spline wall carry none (`placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`).
