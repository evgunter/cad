---
id: a-ray-reads-vertices-and-edge-ends-its-count-never-reaches
kind: issue
title: a ray reads vertices and edge ends its count never reaches
status: parked
opened: 2026-12-13
priority: P1
cost: M
blocked_on: [a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past]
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
