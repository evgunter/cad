---
id: main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary
kind: issue
title: main red: a boxed loft's build parts from its f64 witness at pcurve_iso_boundary, so m10_4's loft-section row refuses flip_crossing
status: closed
opened: 2026-12-22
priority: P1
cost: M
branch: boxfinish/a-boxed-loft-certifies
closed: 2026-12-23
pr: 9843
---

Found by the switch's deletion (`delete-the-box-scalar-sweep-leaf-switch`). It is main's own red:
the row fails on main `070c2daef1` (measured, the test profile at opt-level 1, default ε).

`editor-core` `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure` pins one
certified leaf for a straight loft of a `w × 1` m section, `w = 2 ± ε/16`. The drive refuses its one leaf:
`FlipCrossing`, the loft's node, `pcurve_iso_boundary` from `Positive` to `Zero`.

- The records part before the loft's finish, while its walls' rows are minted: entry 770 of the
  node's record, on the deletion's branch, where the box lane goes on to certify an edge
  (`session_box_reach`, `nurbs_span_meter`) and `f64` reads a row's interval (`pcurve_interval_meter`).
- They do not part there at a box of no width.
- `the_lanes_record_alike_at_the_nominal_interval::loft_prism` is red on main too, at the nominal, its
  first difference `pcurve_interval_meter` against `session_box_reach`: the same two routes. That
  the two rows have one cause is inferred, not traced.

**Turned red by PR 9677** (`f243c72b6`, 2026-12-20). Measured: on its first parent `f2a51e8cb` the drive
certifies its leaf and `loft_prism`'s lanes agree. The merge itself was not built.

**Cause (traced).** That PR states a strut as the row of both its walls only where `loft::one_row` found
the two nets equal value for value (`SpanLocate::same_structure`), which no value wider than a point is. `f64`
stated 4 of the 4 struts so and the box 2; the others went to one wall's image. `f64` then reads the
second wall's column against its chart's low end (`Positive`) where the box reads the one wall's at
`u = 0` (`Zero`). `loft_prism` has the same cause: rounding gives its columns width at the nominal. So does a
loft whose height is boxed, which refused `Parted`.

**Fix.** Two rows are one where the distance between them is decided within the band
(`geom_brep::contact::one_row`), asked by the loft and by the contact reader; a distance in band
escalates.

`a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided` stands behind
this one: with this fixed, a boxed loft still does not certify.
