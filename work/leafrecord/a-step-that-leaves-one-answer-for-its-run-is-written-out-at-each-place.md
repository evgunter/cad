---
id: a-step-that-leaves-one-answer-for-its-run-is-written-out-at-each-place
kind: issue
title: A step that leaves its answer on the record in place of its run is written out at each place that takes one
status: open
opened: 2026-12-28
priority: P3
cost: E
---


Found by the review of PR 11934, which wrote it twice.

A reader answers one question by different routes at a member and over a box, and the record is to hold the
answer and not the route. It runs its reading in `geom_core::k_stats::step`, asks `rests_undecided` of it, reads
a sign off the outcome, drops the run where there is a sign and nothing was left undecided, and then logs the
sign by `answered`. Two places do so:

- `wall_crossing` (`crates/topo/src/boolean/reduce.rs`): the face holds no crossing strictly inside the span.
- `departure` (`crates/geom-brep/src/curve_face/carrier_distance.rs`): the side that a span leaves a surface to.

Each spells the condition once, and hands it both to `step` and to the line that logs. **What can go wrong**: a
place where the two drift apart drops a run and leaves nothing in its stead, or leaves both. Nothing checks it.

**To do**: one door in `k_stats` that takes the name, the run and the reading of its sign, and does all of it.
`crates/geom-core/src/k_stats.rs`'s other doors are the ones to weigh it against: `ask` keeps its readings where
it cannot answer and takes a question's own answer type, and `read_in_turn` is of several attempts.
