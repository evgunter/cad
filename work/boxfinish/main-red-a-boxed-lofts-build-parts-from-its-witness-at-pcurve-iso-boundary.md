---
id: main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary
kind: issue
title: main red: a boxed loft's build parts from its f64 witness at pcurve_iso_boundary, so m10_4's loft-section row refuses flip_crossing
status: closed
opened: 2026-12-22
priority: P1
cost: M
closed: 2026-12-23
pr: 10036
branch: boxfinish/a-wall-is-compared-with-its-edge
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

Not measured: the merge that turned it red, and which reading of `pcurve_iso_boundary`
(`geom-brep/src/pcurve_cache.rs`) takes the other sign.

`a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided` stands behind
this one: with this fixed, a boxed loft still does not certify.

## Closed

The loft states the junction of two walls as the row it built, and nothing compares the two copies (`crates/sweep/src/loft.rs`). So the box and its witness take one route, and `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure` certifies its one leaf with its pin off.
