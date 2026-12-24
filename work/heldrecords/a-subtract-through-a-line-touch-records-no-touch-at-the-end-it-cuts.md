---
id: a-subtract-through-a-line-touch-records-no-touch-at-the-end-it-cuts
kind: issue
title: A subtract that cuts through a line touch records no touch at the end it makes, and the gate finishes the body
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by `reachhold/line-touch-end-confirm`, outside its fence.

## What

`crates/topo/README.md` C3: "A record of the touch at each end bounds it,
unless it closes. An end with none is `UnrecordedContact`." A subtract
whose tool cuts through a recorded line touch makes a new end, where a
rim edge of one solid touches a rim edge of the other. In these poses it
writes no record there, and the result finishes at `Bar::Tier3Prime`.

- **Two unit discs about `(0, 0)` and `(2, 0)`, `z ∈ [0, 1]`, their
  seams at `y = ±1`.** They kiss along the ruling through `(1, 0)`, and
  their union holds the face–face record and an edge–edge record at each
  end, `z = 0` and `z = 1`. Less the block `[−3, 3]² × [0.6, 1.6]`, the
  result holds the face–face record and the edge–edge record at `z = 0`.
  Nothing records the end at `(1, 0, 0.6)`.
- **The boss of
  `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`**
  (flat cap tangent to a disc's wall along `z ∈ [0.2, 0.8]`). Less the
  same block it has the record at `z = 0.2` and none at `z = 0.6`. Less
  the slab `z ∈ [0.45, 0.55]` it has the two at `0.2` and `0.8` and none
  at the slab's two walls.

Two cuts of the same kind do write them. The slab taken from the two
discs writes an edge–edge record at each of its walls, and so does the
slab taken from the boss where the boss's rim has its vertices on the
ruling. A split at `z = 0.6` writes one on each side.

## Owed

The record at each end that a subtract cuts into a line touch. The gate
does not see the gap, since it confirms a face–face record without asking
for its ends
(`work/censusread/a-two-carrier-curve-touch-has-no-bounded-locus.md`), so
that row waits on this one or turns these results into refusals.
