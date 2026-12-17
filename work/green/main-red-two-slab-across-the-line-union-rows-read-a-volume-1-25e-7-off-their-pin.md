---
id: main-red-two-slab-across-the-line-union-rows-read-a-volume-1-25e-7-off-their-pin
kind: issue
title: Main red: union_fold_face_face_touch's two slab-across-the-line rows read the union's volume 1.25e-7 off their pinned 17.31906553833 / 18.88906553833 (slow set)
status: closed
opened: 2026-12-01
priority: P1
cost: M
closed: 2026-12-02
pr: 8079
refs: [main-red-two-union-fold-slab-rows-read-a-volume-off-their-pin-since-the-widest-first-merge]
---


Found by `tang/glued-locus-touch` (TANG), outside its fence: a local run of `editor-core`'s whole suite, slow set included, on PR 7936's fix head.

Both rows fail on bare `origin/main` at `ee7f3e59f`, measured in a worktree of its own, with the same numbers as on the branch:

- `editor-core` `union_fold_face_face_touch::a_slab_across_the_line_leaves_the_touch_on_its_pieces`:
  "plate, rod, slab: volume 17.319065413655043", against the pinned
  `17.319_065_538_33` within `1e-7` (`max(1e-7, 100 ε)`).
- `union_fold_face_face_touch::a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side`:
  "rod, slab, plate: volume 18.88906553832597, the first order's
  18.889065413655043". The fold orders now disagree by `1.25e-7`.

Both are slow-set rows, so the per-PR gate does not run them. Whether the pin or the first order's volume moved is the fix's question. The second row says the orders disagree, so one order's volume moved.

## Closed

2026-12-02, PR 8079: a duplicate of `main-red-two-union-fold-slab-rows-read-a-volume-off-their-pin-since-the-widest-first-merge` (the same two rows, the same numbers on hosted job 142410693360), closed into it. The cause and the hold are recorded there.
