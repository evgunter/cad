---
id: a-reflected-body-keeps-a-volume-read-off-its-sources-lifts
kind: issue
title: A reflected body keeps the volume verdict of its source, whose rows are derived again, and the mesher reads a closed net past its seam inside the band uncharged
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by the review of PR 10162, by reading. No pose was found that it
answers wrongly, which is why it is P3.

## What

A closed spline wall's face may lie past its chart's seam only by what the
trimmed volume lane charges, up to the band's zero. Two readers rest on that
verdict without making or charging it themselves.

- **A reflected body.** `AtRestBody::moved_by` carries check 7's verdict
  from the source (`crates/topo/src/finish.rs`, `moved_kept`), and the
  reflection drops every row and derives them again (`Owed::Whole`,
  `moved_and_asked`). The mesher then reads lifts on the image that no
  volume lane has read. A joint within rounding of a seam could be placed
  on its other side.
- **The mesher, inside the band.** It evaluates the net at the chart points
  as they are (`crates/mesh/src/trimmed.rs`, `surface.eval(u, v)` for the
  interior points, and the certificate over each triangle). Where a loop
  runs past the seam by less than the band, the strip is the boundary
  cell's extension, and the mesh's δ is not charged for it. PR 10211 lets
  the mesher read the net repeated past its seam, which settles this half
  if it covers the strip as well.

## Done when

An image's lifts are shown to be its source's under the map, or the seam is
asked of the image. The mesher either never evaluates past the domain or
charges the strip.
