---
id: main-red-a-slab-across-a-rods-touch-line-is-refused-as-a-ring-that-meets-its-outer-loop
kind: issue
title: Main red: a slab across a rod's touch line is refused as a ring that meets its outer loop
status: closed
opened: 2026-12-24
closed: 2026-12-28
---

Two slow rows of `crates/editor-core/tests/union_fold_face_face_touch.rs`
are red on main at `5c6ea8357f`, at ε = 1e-9:

- `a_slab_across_the_line_leaves_the_touch_on_its_pieces`
- `a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side`

Both pass at `f57fda23e0`, the first parent of `bdec82403b`, which merged
PR 10215 (check 9 reads a ring against its outer loop on ellipses too);
the only other commit between the two renders `STATUS.md`.

The union of the plate, the rod and the slab, folded in that order, is
refused at the slab: `ResultInvalid`, `NotFinished`, with two
`RingMeetsOuter` findings, each an `EdgesMeet` of a ring's edge and an
outer loop's (`union_fold_face_face_touch.rs:472`). The rod touches the
plate's face along a line and the slab crosses that line, so a contact
between edges there is the scene's own. Not read further: whether the
body is one that `[topology.tiers]` refuses, and the rows are to expect
that, or the check reads a meeting that is not one. PR 10215's body
says its slow set was measured only in part.

## Closed 2026-12-28

The same finding as
`work/sectarms/main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop.md`,
closed with it.
