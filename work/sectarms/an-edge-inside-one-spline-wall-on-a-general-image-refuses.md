---
id: an-edge-inside-one-spline-wall-on-a-general-image-refuses
kind: issue
title: An edge between two faces of one spline wall refuses when it is no line of the wall's chart
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`geom_brep::one_smooth_line` compares the two sides' images of an edge only
where both are iso lines of the chart. Two faces of one spline wall that part
along any other curve refuse when an operation describes that edge again:
`LeverArm(Seam)`, margin `Invalid`.

The plainest pose: a closed spline wall held as two faces that part along a
slanting curve, so that no line of the chart parts them, and a pocket away from
it. No door makes such a body today that I know of. The image alone is held by
`a_side_that_leans_away_between_two_stations_refuses`
(`crates/topo/src/boolean/one_record_seam_rows.rs`), whose sides truly part.

What cures it: the two images compared as wholes, by their control points on
one set of knots, and the image shown off every line of the chart that allows a
corner by the hull of its control points.
