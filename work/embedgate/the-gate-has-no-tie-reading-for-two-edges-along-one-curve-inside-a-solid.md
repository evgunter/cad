---
id: the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two curved edges of one solid along one curve, and refuses SelfContactUnread (EdgeCurve)
status: open
opened: 2026-12-07
priority: P1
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

## Measured on the gate's landing census (2026-12-15)

`closure.yml` on PR 9341 (run 49464544852) took `sweep::all` whole. There,
two rows refuse `SelfContactUnread { solid: 1v1, cells: [Edge(31v3),
Edge(42v1)], kind: EdgeCurve }`. Both are red on `embedgate/gate`
`2cbeae2f3a` and green on main `adb627477f`, run in CI's closure
configuration:

- `face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`:
  the bridge union handed the first union's face–face record
  (`crates/sweep/tests/face_face_touch.rs:277`, "∪ bridge").
- `face_face_touch::a_cut_reads_the_records_its_tools_solids_hold`, at its
  tool's bridged rod (`bridged_rod(0.0, true, true)`, the panic at
  `face_face_touch.rs:957`).

On main the body is one solid. It holds the landed plate/rod-wall record,
its volume matches the closed form to 1e-9, and tier 3′ passes with the
record (`face_face_touch.rs:259-272`). So a valid body is refused here,
and the row is now P1. The two edges' carriers were not read by kind.

