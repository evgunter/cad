---
id: a-ray-reads-vertices-and-edge-ends-its-count-never-reaches
kind: issue
title: a ray reads vertices and edge ends its count never reaches
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
blocked_on: [a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past]
branch: attempts/on-demand
---


## The finding

`edge_meets` reads every vertex and edge end up front
(`EdgeMeets::vertex` logs through `decide_magnitude`), including those
the crossing count never reaches because it turned definitely before
them. Inside the reader door an undecided one is an escalation in an
answering attempt's frame. Outside it (the point-in-solid rays,
`solid_contain::cast_ray`) a vertex decided clear is logged as a
verdict where the count never reaches it, so a leaf that leaves it
undecided and a witness that decides it hold records of different
length with no decision turned. Weighed on PR 9097: the walk reads a
vertex or an edge end only when the count reaches it.

## The unit (third of four; needs no ruling; after the one-sided door, which shares `edge_meets`)

- Vertices and edge ends are read on demand. A vertex candidate that
  reads clear when reached leaves the cluster it joined, so clusters
  are formed after the reads of the candidates they hold, or re-formed.
- The span reading's graze mark is the same kind.
- Check that no `f64` answer moves; a pin that moves is a finding to
  report, not a number to restore.
- Acceptance: the `nested` `vertex` line is gone; a row over a leaf
  whose ray has an undecided vertex beyond the count's turn, read
  through the point-in-solid rays, has the witness's record length.

## Measured on the tilted cut (2026-12-13, the reader door's lane, head `546ce4252a6`)

Serial drive, a trace at each `read_in_turn` answer. At ±0.025 the two
half leaves, and at ±0.05 the four leaves of width 0.025, each hold one
answering side read on aim 0 with four kept escalations, all straddling,
all from ONE edge of the cut that the ray passes: `side_at_infinity_edge`
(its gap, about [0, 0.67]), `side_at_infinity_advance` twice (is the
edge behind the ray's start) and `side_at_infinity_edge_span` (is the
closest point inside the edge). Every one is this row's kind: a reading
the answer never uses. The driver read the node's first and bisected;
the leaves of width 0.0125 certify with nothing kept. Dropping the
four certifies at width 0.025: 2 and 4 leaves against today's 4 and 8.
No answer kept a terminal escalation, and none was of another kind.
So this unit is the one that moves the tilted cut's leaf counts; its
acceptance adds those two counts.

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).

- 2026-12-24 — **Dispatched (ATTEMPTS), letter M, single and full**, stacked on `attempts/one-sided`: how clusters form decides which side a ray reads, so it takes more than reading.
