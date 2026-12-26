---
id: a-slab-across-the-line-union-is-refused-for-a-ring-that-meets-its-outer-loop
kind: issue
title: A slab united across a line touch is refused: a ring meets its outer loop on two faces (a slow row, red on main)
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`crates/editor-core/tests/union_fold_face_face_touch.rs`,
`a_slab_across_the_line_leaves_the_touch_on_its_pieces` (slow set), fails
with main's `crates/topo/src` in the tree (2026-12-24, local, opt 0). The
order `plate, rod, slab` is refused at its third member:

```
ResultInvalid: RingMeetsOuter { .., contact: EdgesMeet { .. } }, on two faces
```

Four closed rows on this test were about a volume off its pin. This is
another failure: the union no longer builds. Not bisected. Found by PERF's
own-pairs lane (PR 10591), whose change does not cause it: the row fails
alike with and without it.

**2026-12-26:** `a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side`
in the same file is refused the same way, at the same member and on two
faces. Seen by SECTARMS on PR 11433, which changes how a loft's walls are
stored; neither row holds a loft. Not run on plain main.
