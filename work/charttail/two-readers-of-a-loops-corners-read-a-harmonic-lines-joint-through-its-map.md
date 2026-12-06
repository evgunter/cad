---
id: two-readers-of-a-loops-corners-read-a-harmonic-lines-joint-through-its-map
kind: issue
title: chart_region's harmonic arm and pcurves_rings' outer chain read a joint of two coordinate lines through the images' maps, not Lift::joint_point's corner
status: open
opened: 2026-12-05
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

## 2026-12-06: `chart_region`'s half done (`embed/joint-lift`)

EMBED's joint-lift unit takes the first reader: `pcurve_entry` reads the
joint it is passed for every image that lies on a coordinate line one
way (`Pcurve::coordinate_line` with a rate), a harmonic one as an iso
one. Its vertices move by at most 8.9e-16 over the topo, sweep, mesh and
editor-core fast sets at three ε, and one verdict turns:
`pcurves::pole_slit_tests::a_body_stated_periods_off_reads_downstream_as_its_principal_twin`,
whose face 6 periods below refused `TouchingBoundary` on a seat corner a
rounding off `π`, now reads as its principal twin (the row re-stated so).
`pcurves_rings`' `Outer::of` is not touched: still open here.
