---
id: the-near-run-reads-from-the-shared-edges-own-span-where-the-far-run-reads-its-whole-carrier
kind: issue
title: the near run reads from the shared edge's own span where the far run reads its whole carrier
status: closed
opened: 2026-12-05
priority: P1
refs: [a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision]
closed: 2026-12-06
---


The run the embedding question levers a pair at is read from "what the
two faces share" (`[topology.tiers]`). The far run reads that as the
shared edge's whole carrier: `geom_brep::extent`'s `Locus::of` reads
a line and a circle about themselves and pieces an ellipse, a spiric
oval and (since `embed/spline-locus`) a spline over the whole curve,
so a face's extent along the edge is no distance from it.

The near run on `origin/embed/near-run` (unmerged when this was
filed) reads it as the edge's own span: `injective/near_run.rs` reads
a shared edge's distances "from `edge`'s own span"
(`RunFrom::Span(carrier, span)`, `geom_brep::extent`), for every
kind, a line's segment included.

The two readings of what the pair shares differ, and the longer
distance is the permissive one: a stranger beside the carrier's
continuation past the shared edge's end reads its distance to the
edge's end as near run, where the far run would read it beside the
carrier. Which locus the near run should read is a design choice;
`a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`
is to state one locus for both readings.

Measured since, on `embed/near-locus-probe`: read from the whole
carrier, 817 of the tour's pairs in 31 main-certified bodies read a
lever inside the band; read from the span, a constructed wedge reads 25
bands at the reader where its true near run is half a band. The
question is with the designers.

Coupling: the far run's public doors (`EdgeLocus::of`,
`BoundaryStations::run_from_edge`, `run_from_edge_by_covers`, and
`WedgeReach::run_from_edge` / `runs_from_edge`) still take the shared
edge's span, and it is unread there. The argument is narrowed once the
near-run unit settles which locus both readings take.

## Closed

Answered by Ev's ruling on PR 8452 (2026-12-06): beside what two faces
share nothing is levered at a run, near or far, so there is no near
run whose locus needs choosing. The near run comes out as a lever on
the asks' unit (`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`,
PR 8408), and the far run with tier 3's kept runs on
`no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`,
which now carries the coupling above (the far run's doors that take an
unread span).
