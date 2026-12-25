---
id: a-gap-between-a-struts-two-rows-wider-than-the-band-reads-out-across-a-crease
kind: issue
title: A gap between the two rows of an edge that a spline face uses twice reads out of the face where a crease makes it wider than the band
status: open
opened: 2026-12-23
priority: P2
cost: M
---

A spline face's trim holds two rows of an edge that the face uses twice (a
strut or a seam), and its point door counts crossings with both
(`Trim::place`, `crates/topo/src/spline_trim.rs`). Between two rows that
part, the parity reads out of the face, though the face lies on both sides
of the edge. Such a face is placed at the whole band (`chart_clearance`,
`crates/topo/src/cell_region.rs`), which holds the gap only where it is
narrower than the band.

**Across a sharp crease it need not be.** Two flat sheets meet at a half
angle of 2° along `u = 1/2`; a strut bows between them, 0.9 ε from each, and
its two rows are stated one on each sheet, each certifying at 0.9 ε. The
rows then stand 26 ε off the crease on either side. Of five cells of the
face across that gap, one reads `Outside`; `validate` and
`validate_pcurves` find nothing. At 3° and more, or 0.6 ε and less, none
does. The body is `second_probe::creased_strut`'s, on the branch
`embed/spline-trim-error-second-9e25c6`.

Main reads the same: this is not from the certified errors of
`a-spline-faces-trim-gives-no-error-so-its-stops-are-read-at-the-whole-band`.
**P2**: a wrong side, but on rows planted by hand. No door is known to make
two rows of one edge on one face that part: a strut's are one image, and a
seam's lie a period apart.

## What it would take

An error for the gap, read as a vertex's joint is
(`spline_stops::vertex_errors`): the farthest that the chart reaches from
the edge over the hull of the two rows, span by span, a seam's second row
moved by its period. A cell within that of the edge is undecided, and past
it both rows are crossed or neither is. Then such a face could also be
placed by its chart point, as any other.
