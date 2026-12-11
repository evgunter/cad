---
id: two-definitions-of-a-coordinate-line-lifts-corner-and-clearances-iso-of
kind: issue
title: Lift's corner reads a coordinate line only off an iso image, clearance::iso_of also off a harmonic with a constant channel: two definitions of one fact
status: closed
closed: 2026-12-05
pr: 8328
opened: 2026-12-05
priority: P3
cost: M
parent: the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole
---


Found by EMBEDCHART's unit
`a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`
(branch `embedchart/extent-sliver`), from its designers' probes
(`origin/embedchart/design-sliver-A`, `origin/embedchart/design-sliver-B`).

## Finding

Two readers decide whether a chart image is a coordinate line, and
they disagree:

- `crates/topo/src/pcurves/lift.rs`, `Lift::corner` (and through it
  `Lift::joint_point`, `Lift::exit_point`, `Lift::runs`,
  `Lift::stored_corners`) reads `LiftedRow::held_line`, which is
  `Pcurve::held_line`: an `IsoLine` or `IsoArc` only.
- `crates/topo/src/clearance.rs`, `iso_of`, reads those and also a
  `Pcurve::Harmonic` one of whose channels is constant (an `Angle` of
  winding 0, or a `Free` channel with `a = b = l = 0`), as exact
  structure.

So a harmonic image that holds a coordinate is a line to the extent
(`clearance::extent_of`, which meets a joint into a monotone row with
the held row's end) and to the certificate's `Use::iso`, and is no
line to `Lift::corner`, whose joint point there is the row's own end
through its map. Designer A's probe (per-axis `extent_of` reading
`Lift::joint_point`) had to read `iso_of` of the neighbour beside it to
close the corners, because `joint_point` saw no corner at a harmonic
line.

## What a fix needs

One definition. Widening `Pcurve::held_line` (or `LiftedRow::held_line`)
to the harmonic case widens every caller of `Lift::runs` and
`Lift::stored_corners`: `props/quad_lane.rs`, `chart_region`,
`spline_trim.rs`, `boolean::spline_known`, `replace_face.rs`, each to
be read for what a harmonic held line does to it. Measured with the
region reader below: every reader but `chart_region` sits on spline
charts, where no image is harmonic, and the verdicts that turned are
`chart_region`'s, two refusals its own row named a rounding (below).

## 2026-12-05: the corner meet is a second spelling too

Since `embedchart/extent-sliver`, `clearance::extent_of` meets a
corner itself: where the chain passes from a row holding an axis (by
`iso_of`, so a harmonic line too) to a row moving monotonically on it
(any monotone image, iso or not), the mover's end there is the overlap
of the two rows' end enclosures. `Lift::corner`, the meet
`Lift::joint_point` documents as the one spelling for its readers
(`props::quad_lane`, `chart_region`, `spline_trim`,
`boolean::spline_known`, `replace_face`), meets only two iso lines,
by their held values. `extent_of` could not read through it: its mover
is in general no held line. Unifying the coordinate line (above) would
let `Lift::corner` serve a harmonic held line; the mover's end would
still be the extent's own overlap. `Lift::joint_point`'s doc now names
both.

## 2026-12-05: evidence (`embedchart/extent-meet-disjoint`)

The two readings of one corner can be disjoint, not only differ. On the
coaxial seam's torus at `Interval` the row holding `v` encloses
`−π/6` and the column `u = 0` leaving it reads `v` at its edge's stored
parameter, `1.5e-14` short of the row's enclosure: the lift's corner
(the held values' meet) and `extent_of`'s (the two ends' overlap) are
then not even comparable. `extent_of` now leaves such a joint unmet. A
reading of the corner through the lift's own meet would close both.

## Closed (EMBEDCHART, 2026-12-05)

`embedchart/clip-end-k`: one definition, `geom_brep::Pcurve::coordinate_line`,
an iso image's stored line or a harmonic one of whose channels is
constant by structure while the other moves linearly. `LiftedRow::held_line`
(so `Lift::corner`, `runs`, `stored_corners`, `joint_point`,
`exit_point`) and `clearance::iso_of` both read it; `Pcurve::held_line`
stays the iso variants' stored line, which it filters. `iso_of` no longer
admits a constant channel beside a sinusoidal one, which no mint makes.
The callers, traced: `quad_lane`, `spline_trim` and `boolean::spline_known`
read lifts of spline charts, which hold no harmonic image, so nothing
moves for them; `chart_region`'s harmonic arm reads its own exact
straight form, not the joint; `replace_face`'s row is an `IsoLine` and
its neighbours on a spline chart are iso images too. The new reader is
`clearance::boundary_of`'s image ends, which read the lift's joint
points. `extent_of`'s overlap meet stays its own: its mover is in
general no coordinate line.

## 2026-12-06: the region reader (`embed/harmonic-corner`)

`Pcurve::coordinate_line` stands as EMBEDCHART landed it. Measured where
a definition that also admitted a constant channel beside a non-linear
one would differ: 82 stored images over the topo, sweep, mesh and
editor-core fast sets and the sweep injectivity suite (a probe at
`PcurveCache::certify` only), every one a cylinder ruling at the
symbolic scalar whose axial `cos` and `sin` terms are one symbolic zero
that is no literal; filed on PCERT
(`at-the-symbolic-scalar-a-cylinder-ruling-holds-no-coordinate-line`).

`chart_region`'s polygon now reads the joint for a harmonic image that
lies on a coordinate line, as it does for an iso image. Its vertices
move where an image's own end and the joint it is passed differ, which
nothing bounds, so no guard holds the figure: a probe in `pcurve_entry`
(the joint against the harmonic arm's own value) over the topo, sweep,
mesh and editor-core fast sets at the default ε and the topo and sweep
reader rows at 1e-6 and 1e-12 read 3348 vertices of built bodies in 34
tests, 746 moved: by at most 3.55e-15 (8 ulp, the pole-slit row's seat
corner at 6 periods, `0x400921fb54442d20` to `0x400921fb54442d18`, `π`)
save one, a peg a kilometre from the origin (`topo`
`mate5_cyl_eps_rung::a_far_peg_levers_its_tilt_from_its_own_origins`,
`u` from `1.2` to `1.1999999999345605`, 6.5e-11), whose verdict holds.
Two pinned verdicts turned: the face of
`pcurves::pole_slit_tests::a_body_stated_periods_off_reads_downstream_as_its_principal_twin`
6 and 10 periods below, which refused `TouchingBoundary` where its
stated end `π − 6τ` (and `π − 10τ`) rounded its seat's corner ulps off
`π` read through the image's map, now reads as its twin does: the corner
is the meet of two held values, `π` exactly, and with the arm reverted
the row reads the refusal again. This closes `chart_region`'s half of
`work/charttail/two-readers-of-a-loops-corners-read-a-harmonic-lines-joint-through-its-map.md`.