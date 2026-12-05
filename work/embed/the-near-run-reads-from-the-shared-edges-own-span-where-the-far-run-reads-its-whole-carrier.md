---
id: the-near-run-reads-from-the-shared-edges-own-span-where-the-far-run-reads-its-whole-carrier
kind: issue
title: the near run reads from the shared edge's own span where the far run reads its whole carrier
status: open
opened: 2026-12-05
priority: P1
design: true
refs: [a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision]
---


The run the embedding question levers a pair at is read from "what the
two faces share" (`[topology.tiers]`). The far run reads that as the
shared edge's whole carrier: `geom_brep::extent`'s `Locus::of` takes a
line and a circle whole, and `locus_span` cuts an ellipse, a spiric
oval and (since `embed/spline-locus`) a spline over the whole curve,
so a face's extent along the edge is no distance from it.

The near run on `origin/embed/near-run` (unmerged when this was
filed) reads it as the edge's own span. `Strangers::near_from_edge`
reads its FROM pieces from `Chords::of(shared)`, which cuts them over
`span` for every kind: a line is the one segment
(`from: vec![piece(span)]`), a circle's arc is eight pieces of the arc
(it is also read about its whole circle, which only raises the bound),
a conic or a spline is its arc in pieces.

The two readings of what the pair shares differ, and the longer
distance is the permissive one: a stranger beside the carrier's
continuation past the shared edge's end reads its distance to the
edge's end as near run, where the far run would read it beside the
carrier. Which locus the near run should read is a design choice;
`a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`
is to state one locus for both readings.
