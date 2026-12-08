---
id: the-gate-has-no-tie-reading-for-two-edges-along-part-of-one-carrier-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two line edges of one solid along part of one line, and refuses SelfContactUnread (EdgeSpan)
status: review
opened: 2026-12-07
priority: P0
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
pr: 8750
---



## Finding

The gate reads an edge–edge record inside one solid as a tie only where the two are line edges whose ends are one vertex, one point key or tied, at both ends (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). Two line edges along part of one line refuse `SelfContactUnread { kind: EdgeSpan }`: the shared span ends inside an edge, at a point no boundary names. Two curved edges refuse `EdgeCurve` (`the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid`).

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's edge–edge count (about 23 workspace-wide, mostly `sweep::all`) does not split by kind.
