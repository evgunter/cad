---
id: the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two faces of one solid against each other, and refuses SelfContactUnread (FaceFace)
status: open
opened: 2026-12-07
priority: P2
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). A face–face record inside one solid refuses `SelfContactUnread { kind: FaceFace }`. An area contact inside one shell refuses already (`TouchesItself`). A tangency along a line or at a point between two faces of one solid is what reaches this kind.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census on `embedgate/gate` saw 1 in `sweep::all` outside its sample, uncounted.

## Measured: the two landing blockers hold one (2026-12-15)

`face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it` and `a_cut_reads_the_records_its_tools_solids_hold` hold one face–face record: the plate's face `y = 2` and the rod's wall, a plane and a cylinder tangent along the line `x = 0, y = 2`. Its kind is unread, hidden behind the solid's `EdgeCrossing` finding (the gate reports one finding per solid). Both bodies are valid on main. Building them needs this kind, the crossing row's point meeting and the cylinder widening (`the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point`).

