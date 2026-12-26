---
id: a-face-with-no-width-oblique-to-its-neighbours-holds-their-run-apart
kind: issue
title: A face with no width that stands oblique to its neighbours holds their run apart
status: open
opened: 2026-12-26
priority: P3
cost: E
---

## The finding

A face with no width has all its points on one line, so the face-pair door
(`topo::boolean::carrier_pair`) reads its neighbours' planes as holding it.
Where the pair's orientation is a decided right angle, the merge takes the
two as two carriers (`Body::pair_continues`,
`crates/topo/src/merge_faces.rs`). Where it is oblique, the merge links
them: the face is then in a run with its neighbours, and holds two of them
on different planes in one run. That run is read whole, no record holds it,
and it stays (`neighbour_runs::run_is_one`).

Nothing wrong is built. What is lost is a merge: two neighbours in that run
that one record does hold stay two, because they are chained to the third
through the face with no width.

No body is known that does it. A face with no width is itself a thing that
an operation should not leave.
