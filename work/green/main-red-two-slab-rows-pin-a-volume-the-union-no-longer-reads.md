---
id: main-red-two-slab-rows-pin-a-volume-the-union-no-longer-reads
kind: issue
title: Main red (slow set): union_fold_face_face_touch's two pinned-red slab rows stop on a volume 4.7e-9 from their pin
status: open
opened: 2026-12-14
priority: P1
cost: E
---

Found by SPLICE lane H, reproduced on main `9d7ab2580` (2026-12-14, local, ε 1e-9, slow set).

`crates/editor-core/tests/union_fold_face_face_touch.rs` has two `pinned_red` rows that each still stop, but on a message their pin no longer matches:

- `a_slab_across_the_line_leaves_the_touch_on_its_pieces` is pinned to `plate, rod, slab: volume 17.3190654136`. It now reads `volume 17.319065418384486`.
- `a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side` is pinned to `the first order's 18.8890654136`. It now reads `the first order's 18.88906541838449`.

The "plate, rod, slab" order's volume moved 4.7e-9, toward the closed form 17.319065545842, and is still about 1.27e-7 under it. The work/quad cause these pins cite stands. Not bisected. The closed rows `main-red-two-slab-rows-of-union-fold-face-face-touch-miss-their-volumes` and its two siblings record the old 17.319065413655043.

Wanted: find the merge that moved it, decide whether the new volume is right, and re-pin to it (or fix the kernel).
