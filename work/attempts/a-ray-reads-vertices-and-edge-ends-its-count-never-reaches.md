---
id: a-ray-reads-vertices-and-edge-ends-its-count-never-reaches
kind: issue
title: a ray reads vertices and edge ends its count never reaches
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P1
cost: M
pr: 10525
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

## Closed (2026-12-24, PR 10525)

A vertex, and the place where an edge's line passes the ray short of being
inside both its ends, waits on the ray (`solid_contain::Waiting`) and is
read where the count reaches it (`ray_walk::Crossings::first_count_as`,
whose doc states when a cluster is formed and why the count is the same).
An edge passed behind the ray's start is dropped before its gap is asked.

**What moves the tilted cut's leaf counts is the order of an edge's own
questions, and not the waiting.** An edge is asked where along it the ray
passes before it is asked its gap, so one passed behind the start or past
an end leaves no escalation of its gap. By mutants, read door shut, at
± 0.025, ± 0.05 and ± 0.2, before main's PR 10731 was merged in: 2, 4 and
18 leaves; 4, 8 and 58 with the gap asked first; and 2, 4 and 18 with
every waiting place read at the first cluster. With the door open
at ± 0.2, 0 leaves certify and 2 part, the same with every place read at
once, and 3 certify and 2 part with the gap asked first.

Two more documents certify wider leaves for the same reason, and not for
the waiting: with every waiting place read at once both drives have the same
receipts and shares. At ε = 1e-9 the tilted cut with a pocket, read door
shut, certifies 0.161 of its 0.4 box in 15 leaves, where main at
`8a9c9927d6` certifies 0.113 in 18. The slab sliding across an angle's leg
(`a_slab_sliding_across_an_angles_leg_certifies_past_the_angles_reach`)
certifies its whole slide in 1 leaf, where main leaves 1 of 16 open.

**No document measured here gains from the waiting.** It is still right: a
count's answer does not rest on a vertex past its turn, so an escalation
read there would be on the answer's record without being part of its reason
(E6), and could part a leaf from its witness. The row that holds it is
`topo`'s `a_vertex_undecided_past_the_counts_turn_leaves_the_witness_record`.

**Taken again on 2026-12-25, with PR 10503's pair walk merged in**: nothing
parts, and the tilted cut certifies whole in every row. With the read door
open, ± 0.1 takes 1 leaf and ± 0.2 takes 2, where main takes 2 and 5 (6 at
ε = 1e-6). With the gap asked first on the same code the counts are main's.
The counts with the door open given above are older than that merge.

What is still read for the whole ray, past the count's turn as well:
`a-face-or-edge-a-ray-meets-past-its-counts-turn-still-sets-the-ray-aside`.
