---
id: main-red-a-tall-rod-leaning-on-a-plate-reads-its-volume-off-its-pin-at-1e-6-since-pr-9529
kind: issue
title: Main red (1e-6): a tall rod leaning on a plate reads its union's volume 4.4e-9 off its pin since PR 9529
status: closed
closed: 2026-12-23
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

## Closed: a move PR 9529 meant, now derived in the row (2026-12-23)

Still red on main `08d1119f6`, on the plate 4 wide alone. The rod leans
ε/150 about the x axis, so its bottom cap's two vertices, at `y = 2.5`,
stand `2.5·lean = 1.667e-8` above the plate's bottom plane at ε 1e-6.
The glue door reads the two planes one carrier and moves the cap onto
the plate's record, `z = 0` (read off the built body: the cap's record
has normal `−z` exactly and its vertices stand `1.6667e-8` off it; the
plate 300 long is glued nowhere, its cap keeps its leaning record, and
its volume is its closed form bit for bit).

Before PR 9529 a plane face was read at the mean of its vertices, so the
cap read where its boundary is. Since, it is read through its record
(`[geom-brep.face-anchored.plane]`: "a face can stand slightly off its
record, as one does that a union glued onto another's plane, and the
offset accounts for that"). The flux of the cap moves by the stand-off
times its area, and the volume by a third of it:
`2.5·lean·(π/4)/3 = 4.36332e-9`, against `4.36333e-9` read.

The rod as posed overlaps the plate by `2.9e-13 m³` (mpmath, 60 digits),
so the union's true volume is the old closed form, and the new reading is
`4.4e-9` over it. That is inside what the coincidence leaves open, the
stand-off times the cap's area (`1.3e-8`), and it is the other side of
the same rule that cures the frustum wedge's cap
(`main-red-the-half-space-flush-with-a-wedge-cap-passes-its-1e-6-stop-since-pr-9529`)
by `1.0e-6`. The row now wants the closed form plus that third, to the
same `1e-9`, so it still tells a cap that is read somewhere else.
