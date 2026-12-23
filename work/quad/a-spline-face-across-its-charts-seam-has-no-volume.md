---
id: a-spline-face-across-its-charts-seam-has-no-volume
kind: issue
title: The trimmed quadrature lane reads a closed net on its knot domain, so a spline face whose boundary runs past the seam refuses its volume and no body holding it finishes
status: open
opened: 2026-12-23
---

Filed by PCERT's closed-seam unit
(`a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension`).

## What

A row whose image runs past the seam of a spline chart closed in a channel
certifies against the chart in its cover: past the seam, the net a period
back (C4). The trimmed lane (`topo/src/props/quad_lane.rs`, `trimmed_face`)
hands the lifted images to `quad::trimmed_patch_face_rounds`, whose
`span_reads` (`geom-brep/src/props/quad/trimmed.rs`) clamps every range to
the knot domain. Read so, a barrel of true volume 3.8084 cut at `u` 0.3 and
0.95 measured 3.8191, certified. `quad::trim_past_seam` now refuses the
face by name, at `props_trim_past_seam`.

So the body does not finish: the door's one finding is
`VolumeUncomputable`. Row:
`topo/tests/a_face_across_its_walls_seam_at_rest.rs`.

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
