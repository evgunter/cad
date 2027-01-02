---
id: a-result-boxes-its-operands-unchanged-faces-again
kind: issue
title: a result reads the box of every face it kept from its operand
status: open
opened: 2026-12-24
priority: P2
cost: H
---

A finished body holds its face boxes (`HeldBoxes`,
`crates/topo/src/face_boxes.rs`), made whole by its finish. A boolean's
result starts with none, so each cut of a chain reads the cover of every
face, though a cut changes only the faces it touched.

Part of `[operations.local]` in `docs/DESIGN.md`.

## What it saves (2026-12-26)

Less than 1% of a cut into a plate. Measured on main 65730a7e312 with a
probe that took each unchanged face's cover, world box and extent from the
operand, after comparing the two faces: instructions of one more cut, in
millions, `--release`, one thread.

| | hole 24 | hole 99 | hole 199 | `Interval`, hole 9 | dimple 24 |
|---|---:|---:|---:|---:|---:|
| the whole cut | 361.1 | 1,376.7 | 2,779.7 | 1,196.6 | 590.9 |
| its finish makes the boxes | 6.0 | 23.9 | 48.2 | 41.5 | 18.2 |
| the same with a carry | 3.1 | 11.7 | 23.4 | 20.0 | 3.0 |
| saved | 3.0 (0.8%) | 12.2 (0.9%) | 24.8 (0.9%) | 21.4 (1.8%) | 15.2 (2.6%) |
| of it, the comparison costs | 0.30 | 1.16 | 2.31 | 0.18 | 0.55 |
| faces found equal | 52 of 56 | 202 of 206 | 402 of 406 | 22 of 26 | 77 of 79 |

- **A plate's two caps are never carried**: every cut changes their
  boundary, and they are the faces with the most edges. That is half the
  cost at every size, and it grows with the holes.
- **The tree costs too little to patch**: `Bvh::build` is 0.37M at 99
  holes. It can be built again whole.

## What it has to show

A stale box is a wrong answer that nobody sees, so the result has to show
that a kept face's cover is what reading it again would give. By reading
`face_cover`, a cover is read from the face's surface, its outline, and
each boundary edge's carrier, span and ends. A face with a chart window (a
sphere, a torus, a spindle) adds its rows, joints and sense.

**A cone's cover also reads its neighbours**: whether it may hold its apex
goes through the lift to the reach of the faces at a joint
(`cone_hull_may_miss_apex`, `stored_reach`). So comparing the face alone is
not enough there.

The one meaning to build is **a face stands where it and each edge of its
boundary stand**: `face_stands` over `edge_stands`. That per-edge fact is
the one that the per-edge carry needs, so this waits on it and does not
make a second. The gate's carry
(`work/embedgate/a-finish-carries-the-embedding-facts-of-unchanged-face-pairs.md`)
compares faces too, by a list of its own
(`work/embedgate/the-carrys-face-comparison-is-a-second-list-of-what-the-embedding-question-reads.md`).
