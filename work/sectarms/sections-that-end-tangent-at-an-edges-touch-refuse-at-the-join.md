---
id: sections-that-end-tangent-at-an-edges-touch-refuse-at-the-join
kind: issue
title: A wedge whose corner edge touches a wall refuses at the join or at its result's check in some poses, and in some orders of one pose
status: open
opened: 2026-12-30
priority: P2
cost: M
---

## What a user meets

A block whose corner edge touches a rod, a cone or a ball from outside, the block standing over the
solid's axis side. Most turns of the block build in every operation. Some refuse, and some refuse in three
orders of six, with words that name the join and nothing the user drew.

## Measured

`f64`, ε 1e-9 and 1e-6. The wall is 0.4 from its axis at the touch, the block's corner square, turned by the
first side's angle from the outward normal of the wall. The seam is turned about the solid's axis, 0 being
on the touch itself.

| Solid | Turn | Seam | Refuses |
|---|---|---|---|
| cylinder, cone | 135, 110 | 0 | `Join(UnpairedLooseEnds)` in `a - b`, `b & a`, `a ∪ b`; the other three build |
| ball | 110 | 0 | the same three |
| ball | 110 | 0.7 rad | `Join(UnpairedLooseEnds)`, all six |
| ball | 20 | 0.7 rad | `Join(SingleSiteSectionLoop)`, all six: a side's whole section is a circle through the touch alone |
| ball | 135 | 0 and 0.7 rad | `ResultInvalid`, a `VolumeUncomputable` of the sphere face (`LoopTurn`), in `a - b`, `a & b`, `b & a` |
| cylinder leaned 1, 10 or 45 degrees off square to the edge's normal plane | 135 | 0 | `ClassificationInvariant`, "two crossing germs of a vertex pair lie along one direction in one sector entry", all six |

At turns 45 and -45 every one of these builds, and at 0.7 rad so do the cylinder and the cone at every turn.

## Why

Read off the poses, and not traced: both sides of the block cut the wall in curves tangent to the edge at
the touch, so four section ends leave it along two directions. To first order each pair is one direction,
and what tells them apart is their bend. `work/tang/conic-ties-outside-the-vertex-on-face-pass-still-read-first-order.md`
is that reading's gap where the vertex is the operand's own.

## Done when

Each row of the table builds at its volume, in every order, or refuses by what the user drew.
