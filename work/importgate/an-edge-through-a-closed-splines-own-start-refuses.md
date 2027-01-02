---
id: an-edge-through-a-closed-splines-own-start-refuses
kind: issue
title: An edge that runs through the start of the closed spline it is stated on refuses at import
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2026-12-27
pr: 11562
branch: importgate/marched-results
---

Found by `importgate/marched-results` (2026-12-26, PR 11562). STEP states no
trim, so a file may state a closed section as one closed spline and put an
edge's vertices where it likes. Where the edge runs through the spline's own
start, `geometry::spline_trim` refuses it:

> an edge that runs through the start of the closed spline it is stated on,
> which the kernel does not yet construct [...]; the lane that would: a closed
> spline opened off its edge

Our own writer states no such edge, and no file of the corpus does.

## Before the trim was read off the vertices

Import refused such an edge too, for another reason. One was made from our own
export of rods of 0.5 and 0.3 m crossing at 90 degrees, united: a loop of two arcs, the
first arc's curve replaced by the whole loop as one clamped spline that starts at
that arc's middle. At ε 1e-9 the whole domain, which was taken for the edge,
refused at one of the spline's own points: "a built spline carrier whose end does
not project onto it". With the trim it refuses as above. The same arc stated as
one spline of its own, joined at its middle, imports both ways.

So nothing that imported is lost by that file. Whether another shape was read as
the other arc and built wrong was not looked for.

## Done when

The spline is opened off the edge, as `build::opened` opens a marched loop, and
the file above comes back with the body it was made from, in both senses of the
edge. Held by a row in `crates/step-import/tests`.

## Closed

`spline_trim` hands such an edge on with the whole loop, and
`build::between_vertices` (PR 11709) reads the print across its own start. The
crossing rods come back with each arc stated on its whole loop, started inside
the arc and outside it: `a_marched_edge_reads_back_across_its_closed_splines_start`
in `crates/step-import/tests/a_marched_edge_reads_back.rs`. The rims of a cut bar
come back in both senses (`a_folded_printed_edge_reads_back.rs`).
