---
id: two-readers-of-a-loops-corners-read-a-harmonic-lines-joint-through-its-map
kind: issue
title: chart_region's harmonic arm and pcurves_rings' outer chain read a joint of two coordinate lines through the images' maps, not Lift::joint_point's corner
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P3
cost: E
---

## Finding

Found by EMBEDCHART's `embedchart/clip-end-k` (its §5 sweep for an
image's end at a corner read through the image's map).

Since that unit, a harmonic image with a constant channel is a
coordinate line to the lift (`geom_brep::Pcurve::coordinate_line`, read
by `LiftedRow::held_line`), so `Lift::joint_point` and `Lift::exit_point`
return the corner (the meet of the two held values) at a cylinder's,
cone's, sphere's or torus's rim-and-ruling joints, as they already did
on a spline chart. `Lift::joint_point`'s doc names it the one place every
reader of a corner reads it. Two readers of a lift's corners still take
the images' maps there:

- `crates/topo/src/chart_region.rs`, `pcurve_entry`: its `IsoLine` /
  `IsoArc` arm reads the `joint` it is passed; its `Harmonic` arm
  evaluates `phase + angle_rate(winding)·t` / `c + l·t` at the entry
  parameter and ignores `joint`. A loop polygon vertex at a harmonic
  corner is then the arriving image's map, an enclosure a few ulps wider
  or narrower than the corner at `Interval` (measured at the crossing
  rods' wall: the rim's map `[−8.9e-15, 9.3e-15]` against the seam
  ruling's held `[−2.88e-14, 2.88e-14]`).
- `crates/topo/src/pcurves_rings.rs`, `Outer::of`: each row's
  `(entry, exit)` is `row.pcurve.eval(..)`, and the joint between two rows
  is bridged from those, never the meet.

No refusal or wrong answer is known from either; the effect is a
rounding of the vertex. The fix is to read `lift.joint_point(i)` in both
(and in `pcurve_entry`'s harmonic arm wherever the image is a coordinate
line), with a row at `Interval` that a map-read vertex turns red.

## 2026-12-06: `chart_region`'s half done (`embed/harmonic-corner`)

`pcurve_entry` reads the joint it is passed for every image that lies on
a coordinate line (`Pcurve::coordinate_line`), a harmonic one as an iso
one. Its vertices move where an image's own end and the joint it is
passed differ, which nothing bounds, so no guard holds the figure: a
probe in `pcurve_entry` (the joint against the harmonic arm's own value)
over the topo, sweep, mesh and editor-core fast sets at the default ε
and the topo and sweep reader rows at 1e-6 and 1e-12 read 3348 vertices
of built bodies in 34 tests, 746 moved: by at most 3.55e-15 (8 ulp, the
pole-slit row's seat corner at 6 periods, `0x400921fb54442d20` to
`0x400921fb54442d18`, `π`) save one, a peg a kilometre from the origin
(`topo`
`mate5_cyl_eps_rung::a_far_peg_levers_its_tilt_from_its_own_origins`,
`u` from `1.2` to `1.1999999999345605`, 6.5e-11), whose verdict holds.
Two pinned verdicts turn, in
`pcurves::pole_slit_tests::a_body_stated_periods_off_reads_downstream_as_its_principal_twin`:
its face 6 and 10 periods below refused `TouchingBoundary` on a seat
corner a rounding off `π`, and now reads as its principal twin (the row
re-stated so). Still open here: `pcurves_rings`' `Outer::of`, and a
third reader through the map, `mesh::walk` (`crates/mesh/src/walk.rs`
~1116, `entry_u: row.entry_exit_points().0.x`), which reads a row's
entry through its image's map where a joint's point is the lift's.

## Closed (2026-12-24, tracker clean-up): merged into `four-readers-still-read-a-row-column-corner-off-a-rows-own-image`

`chart_region`'s half is done. The reader left, `pcurves_rings`' `Outer::of`, is one of that row's four.
