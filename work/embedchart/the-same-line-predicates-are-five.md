---
id: the-same-line-predicates-are-five
kind: issue
title: Five predicates decide whether two line carriers are one line or parallel, each its own way: one_line, stated_parallel, line_alike, one_stored_line and straight_through (and one_plane delegates to geom::same_plane)
status: open
opened: 2026-12-15
priority: P3
cost: M
---

## Finding

Raised by review B of PR 9317 (`embedchart/collinear-chain`). All in `crates/topo/src/injective.rs` unless named:

- `one_line`: two directions, or one and the other's negation, as one value (points).
- `stated_parallel`: a point-scalar body's two stated line directions, one or opposed as numbers.
- `line_alike`: two directions' enclosures may hold one line; it only chooses a plane, held to the band.
- `one_stored_line`: two carriers' directions one value, and the run between their origins along that direction to the point zero (PR 9317's chain arm and straight corner).
- `straight_through`: the chart's clip reading of two line walls through a corner's vertex, its directions' cross product not decided off zero at `SELF_INTERSECTION_CORNER`. It decides by value, and only leaves a corner to the walk.
- `one_plane`: two conics' planes, delegating to `geom::same_plane`.

Each answers a near neighbour of one question (one line, one direction, parallel, may be one) at a different strength: as values, as numbers stated, by enclosure, or by value at a band. No row shows any of them wrong, but a reader choosing one has five to compare. Consolidation would state the strengths once and have each caller name the one it needs.


## 2026-12-15: PR 9408

PR 9408 keeps the straight arm, so `one_stored_line` still serves both the chain arm and the straight corner. The PR adds no line predicate. Its vertex rule decides a vertex on a carrier by the carrier's implicit at the vertex (`on_both_carriers`), not by any of the five.
