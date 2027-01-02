---
id: main-red-a-boolean-of-drawn-overlapping-bricks-refuses-a-held-pierce
kind: issue
title: main red (fuzz): a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one refuses HeldPierceUnbuilt on an intersect, seed 0x5181d2773b796b45
status: closed
opened: 2026-12-26
closed: 2026-12-28
pr: 11976
---


`topo::all` `a_boolean_of_overlapping_solids::a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs:1309`) fails on
`origin/main` at `687c592232` with `CAD_FUZZ_SEED=0x5181d2773b796b45`:

```
Lattice Intersect of [[(1.0, 4.0), (1.0, 3.0), (0.0, 4.0)], [(1.0, 4.0), (3.0, 4.0), (0.0, 4.0)]] and [[(3.0, 4.0), (2.0, 4.0), (1.0, 2.0)], [(2.0, 4.0), (2.0, 4.0), (2.0, 4.0)]]: refused HeldPierceUnbuilt { operand: B, face: FaceKey(8v1), pierced: FaceKey(9v1), kind: Plane, pierced_kind: Plane, placed: true }
```

Found by PR 9980's run of the crate's whole slow set, where it refuses the
same way. On another seed the row passes on main. Not read further.

## Done when

The draw is a deterministic row beside the fix, and the fuzz passes on its
seed.

## Closed 2026-12-28 (GREEN, lane C, PR 11976)

Red on this seed since the row was born (BYPIECE PR 11074, `91c4bf7844f`) and on
main `070f3ba4009`. The draw is a deterministic row, pinned red at every ε:
`a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one_on_a_found_seed`.
The fix is BYPIECE's
`work/bypiece/a-meet-of-drawn-lattice-bricks-refuses-a-held-pierce-outside-the-flush-class.md` (P2).
