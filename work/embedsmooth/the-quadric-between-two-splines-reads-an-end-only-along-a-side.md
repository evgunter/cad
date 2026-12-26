---
id: the-quadric-between-two-splines-reads-an-end-only-along-a-side
kind: issue
title: The quadric between two spline faces reads an end only where each face meets it along a side of its rectangle; along a chart curve, or at a corner on the end's vertex, the pair refuses SecondOrder at once
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [the-second-order-arm-certifies-a-declared-wedge-0-edge, two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator]
---

## Finding

Across an edge tier 3 classes an end, two spline faces are parted by the
quadric between them (`crates/topo/src/injective/quadric.rs`,
`injective.rs` `between_splines`). It takes both faces' derivatives across
one side of each one's rectangle, so it is asked only where that side is
the edge. Three shapes are not read, and refuse `Uncertified` with
`SecondOrder` at once, as every spline pair did before it:

- **The edge is a curve of a face's chart** (`Zero::Curve`): a trimmed
  spline wall meeting another at a cusp. Each line of the rectangle leaves
  the curve at its own parameter, so the edge's height and rate have to be
  read along the row, as `curving` reads a carrier's.
- **A cell holds only the edge's end vertex** (`Zero::Point`): the face
  runs on past the edge's end at an obtuse corner. `cornered` reads that
  shape off a carrier; the quadric would need the depth along both axes
  out of the corner.
- **A cell's corner is the edge's end vertex, with another shared edge
  along its other side** (`Zero::Corner`): two walls that share two edges
  meeting there. The quadric would have to follow both edges at once.

No body is known to reach any of them. The lofts that reach the arm meet the
seam along a side of both walls, with square corners at its ends, or a corner
leaning by up to 0.3 rad where a cut makes the end.

## The separator's own limit

Each of the two faces has to bend off the quadric past the band at tier
3's run, and the two bend off it by their relative curvature between them.
So a pair whose relative sagitta is between one band and two refuses
`SecondOrder` at once, where a face with a carrier, off which the other
bends by all of it, would be parted. A reading that decided the two
sagittas' sum would close the gap. No body is known to stand there.
