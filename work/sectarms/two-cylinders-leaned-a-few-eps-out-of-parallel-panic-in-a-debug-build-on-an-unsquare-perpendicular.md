---
id: two-cylinders-leaned-a-few-eps-out-of-parallel-panic-in-a-debug-build-on-an-unsquare-perpendicular
kind: issue
title: geom-brep: two cylinders whose axes lean a few ε out of parallel trip a debug assertion, that their common perpendicular is square to the picked axis
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 11739 (`importgate/coaxial-blends`), from import's
edges; the code is older than that PR.

## What

`CylinderCylinderPose::ruled` (`crates/geom-brep/src/pair_section/cylinders.rs:462`)
debug-asserts that the common perpendicular of the two axes is square to the
picked axis to rounding (`RigidMotion::square_to_rounding`, 2⁻³⁰). The
perpendicular is `a₁ × a₂` divided by its length. For axes a small angle `φ`
apart the product keeps a rounding of about 1e-16, so the direction is off
square by up to about `1e-16 / φ`, and that passes 2⁻³⁰ for `φ` below 1e-7. A
debug build panics. A release build squares the frame about the axis and
goes on, on a perpendicular that is off by that much.

## A pose

At ε 1.37e-12, `pair_section` and then `carry` on cylinders of radius 1 and
0.3 about

- the origin, along `z` = (0.18979606097868743, 0.05871080169382652, 0.9800665778412416);
- `0.5·x`, along `(z + 20ε·(0.8·x + 0.6·z × x))` made unit, for
  `x` = (−0.9393051761157195, 0.3014308309141343, 0.16384517172206084);

read in the ball of a box of half-side 0.5 about `x`. The axes lean 2.7e-11,
and the perpendicular stands 7.2e-8 off square. Of 240 such poses (leans of
20 to 1,000 ε, 40 directions, two offsets) 218 panic at 1.37e-12 and 6 at
1e-9, all at that line.

## What would close it

A perpendicular that is square to the axes it is read off, or a reading that
says how well `a₁ × a₂` is known at the pair's angle and refuses, or takes the
pair as parallel, where it is not. The assertion then holds and stays.

Done when the pose above, and the 240 around it, are answered in a debug build.
