---
id: the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two edges of one solid crossing at a point, and refuses SelfContactUnread (EdgeCrossing)
status: open
opened: 2026-12-07
priority: P2
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads an edge–edge record inside one solid as a tie only where the two are line edges end to end on one segment (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). Two edges whose interiors cross at a point refuse `SelfContactUnread { kind: EdgeCrossing }`. No boundary names the crossing point, so the question has no shared vertex to read it as.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census counted edge–edge records together, about 23 workspace-wide, most in `sweep::all`. That number does not split crossings from spans.
