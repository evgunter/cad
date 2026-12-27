---
id: an-iso-images-meets-are-not-held-clear-of-the-point
kind: issue
title: An iso image's meets with its neighbours are not held clear of the point a spline face's side is read at
status: open
opened: 2026-12-27
priority: P3
cost: M
design: true
---

`topo::spline_trim::side` counts a face's winding on the images of its edges,
since each stands within ε of its edge at every parameter. **The chain it
counts on is not quite those images.** An iso image is drawn as the segment
between the meets of its line with its neighbours' (`image_pieces` in
`crates/topo/src/spline_trim.rs`, `Lift::joint_point`). Each image's own end is
within ε of its carrier's, and that within ε of the vertex, so on a square
chart a meet may stand up to 4ε from the end that the image itself has.
`Sheet::stands_clear` measures the carriers, the segments from them to the
vertices, and what closes a joint. Here the joint is closed by the meet, and
nothing measures the way there. The point may lie between.

## Measured

By hand-stated loops on a plane, given to the reader: a rectangle of iso images
with sides up to 3ε, its vertices up to 2ε off the meets in each channel, each carrier's ends
half way between its image's own ends and the vertices, so that every distance
is one that the certificates admit. Of 40,000 seeded ones (ε = 1e-9), 2,450 were
answered:

- in 4, the loop through the carriers and the vertices winds round the point
  read at once, **the other way**;
- in 1,356 it winds round it 0 times;
- in 12, that loop is simple and turns the other way from the answer.

One of the 12, in ε, corner by corner: meets (0, 0), (−0.366, 0),
(−0.366, −0.315), (0, −0.315); vertices (1.98, 1.77), (0.32, −1.98),
(−2.35, −1.76), (−1.27, 1.33). It reads `Positive` and runs clockwise.

**Not measured**: a body. Each of these is a few ε either way with every fit
off by a whole ε, and no verb is known to build one, so the row is P3 though
`side`'s docs disclose it. On a larger face the meets move the loop by a few ε
at its corners alone, which by reason, and not by a run, leaves its side.

`props::quad_lane` and the other readers that `Lift::joint_point` lists take
the same meets. Whether one of them answers wrong on such a face was not
looked for.

## The choice

- **Draw the image between its own ends**, and let `close_gap` close each
  joint with a segment, which is measured. The corner of two iso images is
  then no longer one point to the last bit, and each joint with a gap costs the
  sheet's Bézier cells.
- **Keep the meets and measure the way there**: from each image's own end to
  the meet, as a closing segment is. The same cost, asked only where the two
  differ.
- **Ask more of the point near a corner**, by the 4ε in metres. No cells, and
  faces a few ε wide that read today would refuse.

**Done when** the way to a meet is held clear of the point, or shown to be, and
the rectangle above reads `Negative` or refuses, in a row of its own.
