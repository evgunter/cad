---
id: a-touch-beside-an-overlap-is-not-said
kind: unit
title: Two pieces that rest on each other in one place and overlap in another are said to overlap only: the touch is neither recorded nor reported
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: bypiece/a-touch-beside-an-overlap
parent: an-ops-made-cells-are-read-once-against-the-other-pieces
closed: 2026-12-25
pr: 11067
---

## Finding

A bridge over a slab, one foot sunk into it and the other resting on it,
assembled: the `⊔` says one interference finding and nothing of the foot
that rests. `[assertions]` says that each touch and each overlap is a
finding and that "no outcome of the census is silence". The census's
recording loop (`record_at_rest`, `crates/topo/src/census.rs`) recorded
nothing between two groups that overlap anywhere, so no record of the rest
exists for a later door to carry either: a split between the two feet
leaves a side whose pieces touch with no record.

## The cure

The loop records a touch between two overlapping groups where the
census's own reading of that touch (`read_touch`) decides the materials
apart beside it. Every other touch between them is the overlap's shadow
(a corner in a wall it pierces, two walls flush the same way) and stays a
finding, evidence of the interference as before. A pair the census cannot
clear, with no overlap decided, still has nothing recorded.

## Done when

- The bridge says one interference and one `unproven-coincidence`, with
  one record, at f64 and at Interval.
- The crossed bars say one interference, and hold no record.
- An overlap read off touches that are then recorded is still said.
