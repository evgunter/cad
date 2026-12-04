---
id: main-red-two-slab-rows-of-union-fold-face-face-touch-miss-their-volumes
kind: issue
title: Main red (slow set): union_fold_face_face_touch's two slab rows miss their volumes
status: closed
opened: 2026-12-01
priority: P1
cost: E
closed: 2026-12-02
pr: 8079
refs: [main-red-two-union-fold-slab-rows-read-a-volume-off-their-pin-since-the-widest-first-merge]
---


Found by `vgeom/node-failure-site` (PR 7944, which edits the file, so its
slow set ran) and reproduced on a clean main at `38e0b80f64`:
`cargo nextest run -p editor-core --test all -E 'test(/union_fold_face_face_touch::a_slab_across/)'`.

- `a_slab_across_the_line_leaves_the_touch_on_its_pieces` panics at
  `crates/editor-core/tests/union_fold_face_face_touch.rs:305`: "plate,
  rod, slab: volume 17.319065413655043".
- `a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side`
  panics at `:554`: "rod, slab, plate: volume 18.88906553832597, the
  first order's 18.889065413655043". The two member orders differ by
  about 1.2e-7.

Both are slow-set rows, so only a PR that edits the file or the nightly
runs them. Not bisected.

## Closed

2026-12-02, PR 8079: a duplicate of `main-red-two-union-fold-slab-rows-read-a-volume-off-their-pin-since-the-widest-first-merge` (the same two rows, the same numbers on hosted job 142410693360), closed into it. The cause and the hold are recorded there.
