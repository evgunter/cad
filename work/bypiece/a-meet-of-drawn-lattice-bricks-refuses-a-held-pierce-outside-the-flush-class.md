---
id: a-meet-of-drawn-lattice-bricks-refuses-a-held-pierce-outside-the-flush-class
kind: issue
title: A meet of drawn lattice bricks refuses HeldPierceUnbuilt, which the drawn-bricks row does not count among its flush refusals
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P2
cost: E
---


`topo::all`
`a_boolean_of_overlapping_solids::a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs`) is a counterexample
search on a random seed. On seed `0x5181d2773b796b45`, which PR 9980's run of
`topo`'s slow set drew, it refuses:

```
Lattice Intersect of [[(1.0, 4.0), (1.0, 3.0), (0.0, 4.0)], [(1.0, 4.0), (3.0, 4.0), (0.0, 4.0)]] and [[(3.0, 4.0), (2.0, 4.0), (1.0, 2.0)], [(2.0, 4.0), (2.0, 4.0), (2.0, 4.0)]]: refused HeldPierceUnbuilt { operand: B, face: FaceKey(8v1), pierced: FaceKey(9v1), kind: Plane, pierced_kind: Plane, placed: true }
```

The second operand's two bricks touch at z = 2, one's top on the other's
bottom, and the meet refuses a pierce point that it cannot build a vertex at:
both faces are planes and the point is placed, so the pose is one that
`HeldPierceUnbuilt` says no row reaches (two pierces of the operand holding one
point in a face). It is a stated limit of the Boolean (row 2 of that error),
and the row's oracle for lattice draws allows only `FLUSH_REFUSALS`, which do
not hold it.

**Red since the row was born.** BYPIECE PR 11074's merge `91c4bf7844f`, which
added the row, refuses the same draw the same way, and so does main
`070f3ba4009` (2026-12-28). On other seeds the row passes.

GREEN (lane C, round 13) pinned the draw red at every ε as
`a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one_on_a_found_seed`,
beside the random row, which still meets it whenever it draws that seed.
Closes `work/green/main-red-a-boolean-of-drawn-overlapping-bricks-refuses-a-held-pierce.md`.

## Done when

Either the meet builds this draw, or the row counts the refusal among the flush
class's with the sentence that says why bricks with shared faces meet it, and
the pinned draw's wrapper comes off.

## Closed (2026-12-29, `bypiece/boolean-per-solid-2`)

The row counts the refusal among the flush class's, with the sentence that says
why bricks that share a face meet it and the draw itself. The found seed is a
row of its own still, without the wrapper.
