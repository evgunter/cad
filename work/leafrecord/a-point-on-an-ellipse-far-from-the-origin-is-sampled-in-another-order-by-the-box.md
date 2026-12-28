---
id: a-point-on-an-ellipse-far-from-the-origin-is-sampled-in-another-order-by-the-box
kind: issue
title: A point on an ellipse a million off the origin is sampled in another order over the box, so a box of no width parts from its member
status: open
opened: 2026-12-27
priority: P2
cost: E
---

Found by the review of PR 11855, on drawn loops against the readers of
`crates/geom-brep/src/chart_singularity.rs`, at ε 1e-9. Of 24,000 loops at seven half widths, one parts
with nothing open, at widths 0 and 1e-12, for each of the two readers (`place_on_boundary`,
`walk_loop`). The review's own draw found three of the kind. All stand 1e6 off the origin, with the point
on a sampled edge (a spline or an ellipse).

**What parts.** `sampled_near` steps along the edge by how far each sample is off. A hundred records in,
`f64` reads `ChartSingularityRead::OnBoundary` positive where the box, of no width, reads
`SampledClear` positive: it has stepped another way. Both name the same edge in the end, and both
answer alike (`place_on_boundary` refuses, `walk_loop` holds the point on the loop).

**The pose** (as printed): the point (1000000.0965273508, −1000000.2232550476, 999999.2873363026); the
edge an ellipse about (1000000.531968305, −1000000.0797183353, 999999.0734394861), axis
(0.48130438883617327, −0.1825092110346681, 0.8573426812975898), first radial
(−0.4631457288358589, 0.7774562109296551, 0.425508958716505), semi-axes 0.7384097111236915 and
0.4872887242312714, over (6.283185307179586, 8.762939139281457).

No document was driven into it. Not read: which of the walk's comparisons turns at that distance, where
a coordinate's own rounding is 1e-10.

**Closes when** the walk's record is the same at `f64` and over a box of no width on this pose, or the
steps leave the record as one search that says only what it found.
