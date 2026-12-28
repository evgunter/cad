---
id: a-slab-across-the-line-union-is-refused-for-a-ring-that-meets-its-outer-loop
kind: issue
title: A slab united across a line touch is refused: a ring meets its outer loop on two faces (a slow row, red on main)
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-28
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

## Closed 2026-12-28

The same finding as
`work/sectarms/main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop.md`,
closed with it.
