---
id: the-gate-has-no-tie-reading-for-two-edges-whose-faces-leave-their-line-tangent-to-one-side
kind: issue
title: Two line edges a record ties end to end, whose faces leave their line tangent to one side, refuse SelfContactUnread (EdgeSides) at the gate
status: open
opened: 2026-12-07
---



## Finding

The gate reads two line edges a record ties end to end as one shared edge. Each face of one is read against each face of the other, from its own side, for the class tier 3 reads off a shared edge (`census/ties.rs` `across`, PR 8650).

`across` reads three answers: convex, concave, or seam (the other face's sheet in this face's tangent plane, on the far side of the line). Where the other sheet leaves along this one's ray, it refuses `EdgeSides`, since on planes that would be an area contact.

Two curved faces tangent along the line also leave along one ray, and part at second order. Example: the walls of a disc nested in a larger one, tangent along a ruling. That is tier 3's `EdgeClass::End(Cusp)`, which the question's second-order arm reads at a shared edge. Reading it here needs the end's kind (cusp or slit) decided across the tie, as `edge_wedge` decides it for an edge's own two faces.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 1 test: `sweep::all wedge_end_doors::a_nested_aligned_touch_answers_every_op` (`fat ∖ thin`). It was `SelfContactUnread` before, as every record inside a solid was.
- 0 in `topo` and `editor-core` (`ci` profile), and 0 in `topo`'s slit, pinch and one-line files.
