---
id: the-squaring-mints-form-the-seam-as-a-cross-product
kind: unit
title: The squaring mints form a frame's seam as a x (u x a), which does not cancel when the reference is near the axis
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/squaring-cross-form
refs: [8299]
closed: 2026-12-15
pr: 9006
---


## The unit

Found by the stored-frame lane while pinning what its deletion rests on
(2026-12-11, measured against `test_support::polar_distance`, its
claims). `RigidMotion::squared`, `squared_about`, `gram_schmidt`,
`from_aim_and_reference` and `from_axis_and_reference` form the seam as
`u − a(a·u)`, normalized. That cancels when the stated reference is near
the axis: the seam's distance from its rotation is about `u/width`
(width the sine of the reference's angle off the axis), measured 17.5u
at width 1e-1, 1.9e3 u at 1e-3, 1.7e9 u at 1e-9 (0.19 mm on a 1 km
lever), and the decided mints admit widths down to about ε over the
reference's length. The cross form `a × (u × a)` over its length
measured at most 2.0u at every width. The turn and product mints are
within 9u, and chains of 4,000 compositions within 21.2u.

`Frame::rounding` is today the only thing that accounts for a frame
squared from a near-parallel pair, so the stored-frame unit
(`a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect`)
stacks on this one.

1. The squaring mints read the cross form; a sweep for the shape (a
   Gram-Schmidt step on a unit axis) lists every other hit.
2. The mint invariant is pinned per mint against the exact oracle,
   across widths, with its bound stated once at the mints' home.
3. Exact frames stay exact; what the decided mints admit does not move
   at the band's edge, counted.
4. Last bits of every frame minted by squaring move: pins and goldens
   are re-baselined, counted per crate.

## Tier

M. A single FULL review on Fable 5.2: one formula, but every squared
frame in the workspace passes through it.

## Closed

Merged as PR 9006 on 2026-12-15. The row was left open on the tracker by an oversight and closed on 2026-12-18 (found by the definite-sign re-scoping).
