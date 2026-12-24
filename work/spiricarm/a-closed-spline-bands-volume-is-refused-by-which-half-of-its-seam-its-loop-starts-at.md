---
id: a-closed-spline-bands-volume-is-refused-by-which-half-of-its-seam-its-loop-starts-at
kind: issue
title: A closed spline band's volume is refused by which half of its seam its loop starts at
status: open
opened: 2026-12-24
---

Found by canal's unit
[a-fitted-bands-contact-is-read-from-its-description](../canal/a-fitted-bands-contact-is-read-from-its-description.md).

A face that is a whole closed band on a spline chart (two closed rims and one
seam, the seam a wrap edge at the column `u = 0`) can be refused at check 7,
`VolumeUncomputable` with "a NURBS-face boundary image runs past the seam of
its closed chart" (`crates/geom-brep/src/props/quad/trimmed.rs`,
`TRIM_PAST_SEAM`), though its region is the chart's whole domain.

Both halves of the seam store the image `u = 0`. The loop's lift is anchored
at the loop's first half-edge, so where the rim that follows it runs against
`u` the lift takes the region to `u` in `[-1, 0]`.
`crates/topo/src/props/quad_lane.rs`'s `past_its_seam` then turns the
rectangle away, and the trimmed lane refuses. The same face with its seam
named at the column `u = 1` lifts to `[0, 1]` and is measured.

**A body.** A rod of radius 0.010 about `x` with a blind hole of radius
0.003 about `y`, its mouth blended by a ball of 0.0005 whose band the kernel fits
(`OffsetFitLane::fit_blend_spec`, a closed stretch), assembled by hand with
the band's seam a chart line of the fit. With the seam named at the column
`u = 0` the final checks refuse as above at ε 1e-9; at `u = 1` they pass. The
builder is `drilled_and_blended` in
`crates/sweep/tests/a_bands_edges_read_as_its_description_says.rs` at commit
`fb7a1875347`.

What is needed: the lane reads a closed loop's lift moved by the period that
puts it on the net's domain, where one does.
