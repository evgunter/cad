---
id: main-red-a-tall-rod-leaning-on-a-plate-reads-its-volume-off-its-pin-at-1e-6-since-pr-9529
kind: issue
title: Main red (1e-6): a tall rod leaning on a plate reads its union's volume 4.4e-9 off its pin since PR 9529
status: open
opened: 2026-12-20
priority: P2
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`editor-core::all`
`union_fold_face_face_touch::a_tall_rod_leaning_on_a_plate_is_read_where_both_faces_are`
(`crates/editor-core/tests/union_fold_face_face_touch.rs`, `touches`'s
volume check, an absolute `1e-9`) is red at ε = 1e-6 only:

```
a plate 4 wide: volume 251.6194490235978, want 251.61944901923448
```

The move is 4.4e-9 on 251.6, a relative 1.7e-11, far inside ε = 1e-6
at this row's scale; the pin's absolute `1e-9` is tighter than the ε
row it runs at. P2: it reads as a pin of no consequence, but whether
the build moved for a reason PR 9529 meant is the owner's reading.

## The merge

**PR 9529 (`nearpoint/closed-loops`, merge `361a528204`).** Hosted
`probe.yml`, ε 1e-6, slow set: green at `e579735040` (run 50627750877;
only a `[skip ci]` render commit lies between it and the merge's first
parent), red at the merge (run 50626599699), and red on main
`984fda1259` (run 50615673044).

## Reproduce

```
CAD_TOLERANCE_EPS=1e-6 cargo nextest run --profile ci -p editor-core --ignore-default-filter \
  -E 'binary_id(editor-core::all) & test(union_fold_face_face_touch::a_tall_rod_leaning)'
```
