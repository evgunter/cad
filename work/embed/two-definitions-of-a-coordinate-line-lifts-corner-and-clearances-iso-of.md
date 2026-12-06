---
id: two-definitions-of-a-coordinate-line-lifts-corner-and-clearances-iso-of
kind: issue
title: Lift's corner reads a coordinate line only off an iso image, clearance::iso_of also off a harmonic with a constant channel: two definitions of one fact
status: open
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
be read for what a harmonic held line does to it. Unmeasured; no
witness is known to refuse on the gap today.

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
