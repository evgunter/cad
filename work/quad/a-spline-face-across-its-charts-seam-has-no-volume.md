---
id: a-spline-face-across-its-charts-seam-has-no-volume
kind: issue
title: The trimmed quadrature lane reads a closed net on its knot domain, so a spline face whose boundary runs past the seam refuses its volume and no body holding it finishes
status: closed
closed: 2026-12-23
opened: 2026-12-23
priority: P2
cost: H
---

Filed by PCERT's closed-seam unit
(`a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension`).

## What

A row whose image runs past the seam of a spline chart closed in a channel
certifies against the chart in its cover: past the seam, the net a period
back (C4). The trimmed lane (`topo/src/props/quad_lane.rs`, `trimmed_face`)
hands the lifted images to `quad::trimmed_patch_face_rounds`, whose
`span_reads` (`geom-brep/src/props/quad/trimmed.rs`) clamps every range to
the knot domain, and whose point reads past it are the boundary cell's
extension. Read so, a barrel of true volume 3.8084 cut at `u` 0.3 and
0.95 measured 3.8191, certified. The lane was then made to refuse
the face by name, at a decision `props_trim_past_seam`, since retired.

So the body does not finish: the door's one finding is
`VolumeUncomputable`. Row:
`topo/tests/a_face_across_its_walls_seam_at_rest.rs`.

**Where the extension is the wall, the refusal costs a right answer.** Before
it, a wall whose cells beside the seam are one polynomial (a rounded square
tube, its seam mid-side) cut within those cells finished with its true
volume: 4.646 cut at `u` 0.05 and 0.95, as cut at 0 and 0.5. The rows
certified on the extension, and the lane read the same extension. It now
refuses like any other. No constructor in the tree makes such a face: its
rims have to be stated across the seam by the caller.

The rectangle lane has the narrower gap `exact_value` states: a line the
lift moved by a period refuses unless it is an end of the domain.

## Fix

Read the Green form in the cover. The column potential
`F(u, v) = the integral of f from v0 to v` is periodic in `u` on a net closed
in `u`, so a chord cut at each seam it crosses is read on the domain with its
`u` moved a whole number of periods (an enclosure, the move rounds). In a
closed `v`, `F(u, v + P)` is `F(u, v)` and one whole column. Where the two
boundary rows differ in the band, the gap is charged. The mesher has the
same gap behind this one:
`the-meshers-spline-lane-reads-a-face-past-its-charts-seam-on-the-extension`
goes first or with it, since finishing such a body opens the mesher to it.

## Closed

A face past a seam is read on the chart's own net repeated over the laps it
touches (`geom-brep/src/props/quad/cover.rs`), the seam's gap and the moved
knots' rounding charged. That reads a closed `u` and a closed `v` alike,
where the Fix above would have cut the chords. The barrel measures its
closed form wherever it is cut
(`topo/tests/a_face_across_its_walls_seam_at_rest.rs`). A wall with unequal
weights whose knots do not move a lap exactly still refuses, by name
(`a-rational-wall-whose-knots-round-a-lap-on-has-no-volume-across-its-seam`).
