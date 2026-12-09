---
id: the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two curved edges of one solid along one curve, and refuses SelfContactUnread (EdgeCurve)
status: open
opened: 2026-12-07
priority: P2
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads an edge–edge record inside one solid as a tie only where the two are line edges end to end on one segment (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). Two edges along one curve refuse `SelfContactUnread { kind: EdgeCurve }`, whether or not they run end to end.

Two arcs end to end could be named as one shared edge, as two lines are. Two conditions:

- the boundary would read the tied edge's uses on one carrier and parameter;
- their wedges' sides are read along the run, at three points, where the gate confirms the record (`census.rs` `curved_overlap_sides`).

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-07:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 9 `sweep::all` files run whole, 87 tests (`a_coaxial_kiss_along_a_circle`, `wedge_end_doors`, `reach_continuation`, the keel/slit files): 0.
