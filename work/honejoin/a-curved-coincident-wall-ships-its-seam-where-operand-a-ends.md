---
id: a-curved-coincident-wall-ships-its-seam-where-operand-a-ends
kind: issue
title: Two coincident curved walls ship their seam where operand A's copy ends, so the finished body differs by operand order
status: closed
opened: 2026-10-20
closed: 2026-12-26
priority: P3
cost: M
refs: [5368]
---

Found by the second review's re-check of PR 5368 (frozen `1fe2763cf0`, executed, body counts plus border coordinates).

**What happens.** A union of two coincident curved walls ships an unmerged seam where operand A's coincident copy ends. The merge does not join curved faces, so the seam moves with the operand order:
- coaxial rods over z 0..2 and z 1..3 ship the seam circle at z 2 with the lower rod as A, and at z 1 when swapped;
- a slanted cylinder against a coaxial one ships it at z 0 in one order and at the ellipse in the other.

Face and edge counts are equal in both orders; only the seam's placement differs. The merge base behaves identically, so PR 5368 did not cause it. Its design records it as a carve-out to "the finished body is the same in both orders up to the swap" (row `coincident-faces-are-not-imprinted-on-each-other-before-the-lump`, `## Design`, Symmetry), and the pin is `sweep` `curved_coincident_fates::coaxial_rods_border_the_seam_circle_only_where_the_result_holds_it`.

**Owed:** decide whether the merge should join two coincident pieces of one curved carrier, as it does for planes, so that the finished body is order-free. If it should, build it on the merge's ground, then remove the carve-out and its pin.

Moved from FLUSHTAIL to HONEJOIN on 2026-11-20, by `git mv`, when FLUSHTAIL merged into HONEJOIN: FLUSHTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

## Closed (2026-12-26, BORDERS, PR 11252)

The merge joins them: two members' walls that overlap on one carrier are one face
(`crates/topo/README.md`, `[topo.seams]`), so no seam is left where either copy
ends. The coaxial rods over z 0..2 and 1..3 have 4 faces and one set of names in
both orders, where main has 6 and two sets. The slanted rod and the coaxial one
border the same edges in both. The carve-out in the pin is gone with it:
`curved_coincident_fates::the_caps_that_two_overlapping_rods_bury_border_nothing`
and `a_slanted_rod_and_a_coaxial_rod_are_cut_alike_in_either_order` compare both
orders whole.

What is left is a wall that its members close by overlapping all the way round:
`work/borders/a-closed-wall-whose-members-overlap-all-the-way-round-keeps-a-rim-that-turns-on-the-order.md`.
