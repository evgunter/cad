---
id: a-bore-across-a-held-line-touch-refuses-on-its-face-face-record
kind: issue
title: A round bore through the middle or the end of a held line touch refuses CarryRefused Unread on the face–face record
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `reachhold/line-touch-end-confirm`, outside its fence. It is on
main without that branch (main at `cc226939dcd`, `probe.yml` run
51538874754).

## What

Two unit discs about `(0, 0)` and `(2, 0)`, `z ∈ [0, 1]`, kiss along the
ruling through `(1, 0)`. Their union builds and holds the face–face
record. Less a bore along `x` over `[0.5, 1.5]`, radius 0.1, about
`(y, z) = (0.01, 0.5)`, which cuts the touch in two, the subtract
refuses:

`CarryRefused { row: Carried(A), refusal: Unread { record: 2, cells: [Face, Face] } }`

The same bore about `(0.01, 0.8)` through the upper end of the boss's
touch (`sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`)
refuses the same way. A square block in either place builds and keeps the
record.

The refusal is typed, so no wrong record is written. The bore leaves each
wall with a curved boundary across the ruling, where the block leaves a
straight one. **Unmeasured:** which reading of `confirm_face_face_carriers`
(`crates/topo/src/census.rs`) refuses the pieces.

## Owed

The subtract builds, and carries a face–face record for each stretch of
the line that is left.

## 2026-12-28 — a round slab refuses alike (SECTARMS)

A plate with a rod against its side, united with a cylinder lying across the
touch line, refuses `CarryRefused { row: Carried(A), refusal: Unread }` on the
plate's and the rod's faces, with the cylinder along x or along y. A flat slab
in its place builds. So the reading wanted here also stands between a union
and a curved face that the touch line crosses.
