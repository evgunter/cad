---
id: a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation
kind: unit
title: a rigid motion is made by a construction, never from twelve numbers, and a product of frames steps to the rotation nearest it
status: dispatched
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
blocked_on: [a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect]
refs: [8299]
branch: oneround/motion-step
---


Cut from the re-posing census's question on a rigid motion's rounding
(its unit U17; sites
`geom_core::linalg::rigid_motion::{charged_margins, within_rounding,
check_rigid, measured_frame, rounding, exact_sum_of_products,
square_to_rounding}`). Three designers agreed after five rounds
(`analysis/design-fork/what-makes-twelve-numbers-a-rigid-motion`), and
Ev approved both decisions (PR 9007, merged 2026-12-15): a stored frame
means the rotation nearest it, with the re-squaring rule that follows;
and no door takes twelve numbers. Parked on the frame unit, whose branch
it stacks on (both edit `rigid_motion.rs`).

## The finding

`check_rigid` asks whether twelve numbers are a rigid motion by
charging a rounding bound, and `measured_frame` makes a
keep / square / poison decision on a product by the same charge. Nine
floats cannot satisfy six equations, so "is this a rotation" has no
answer at `f64`; the questions with answers are which rotation the
numbers name, and whether anything needs to hand in numbers at all.
The door's two production callers (STEP's placement, the editor's saved
frame) each hold a construction.

## What is built (on the designers' recommended state)

- **No door from twelve numbers.** `check_rigid`, its margin helpers and
  `FrameFault::NotRigid` go, with `display::rigid_of`. STEP builds
  every placement by `build_axes` and `PlacementReMinted` goes. The
  editor's and viewer's frames are a `RigidMotion<f64>` end to end, and
  a saved layout stores an origin, an axis and a reference direction.
- **A product at a point scalar takes one polar step**,
  `M − ½·M·(MᵀM − I)` (`compose`, `carried_by`, `spun_about`,
  `spun_onto`, `turned_onto`, `reflected_by`), except where a factor's
  nine entries are each exactly 0 or ±1, read off the entries: that
  product is exact and is stored as computed. `inverse`, `translated`,
  `with_origin`, `standing_at` and the signed permutations round
  nothing and never step. At an enclosure scalar a product is kept as
  computed. Nothing is measured, charged or poisoned.
  - **The rotations step too.** `rotation`, `rotation_by`,
    `rotation_about_axis` and `rotation_about_axis_by` form products of
    a sine, a cosine and an axis, so their arithmetic can add stretch
    and the approved sentence covers them. They were missing from this
    list until 2026-12-23. One turn repeated 100 times moves a point 1 km
    out by up to 5.7e-11 m from a carrier that keeps its size, and by
    7.6e-12 m with the rotation stepped (probe on
    `oneround/design-direction-1Edp`).
- One function serves the step and the exact arm, beside the squaring
  kernel of `the-squaring-mints-form-the-seam-as-a-cross-product`.
- `crates/editor-core/ASSEMBLY.md` A6's sentence on the predicate is
  re-worded (the `[ev]` PR carries the text).

## What it must show

- Rows that asserted a moved cylinder's axis equals its cap's normal by
  bits are re-stated as decisions at the band: a cylinder and its cap
  moved by a general turn still decide their circle edge and their
  parallelism, at the least admitted ε over the part's own extent.
- `compose(translation(t), f)` keeps `f`'s axes bit for bit.
- Chains: 10,000 products stay within a few rounding units of a
  rotation, against the test-support oracle.
- Base against head on STEP placements (the corpus and generated
  axis/reference pairs near parallel), with what newly refuses, if
  anything, sent to the orchestrator before the PR branch is pushed.

## Not this unit

The
`UnitVec3::measured` family and `map_carrier_stretched` are the row
`a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge`.
Long chains of baked moves are the row
`a-long-chain-of-baked-moves-decides-true-parallels-apart`.

**Tier:** single FULL review (M; a public door goes and
every mint's arithmetic changes; the claims are whether any path still
reads a rounding charge and whether a mirror can be spelled).

## Cut in two, 2026-12-23 (orchestrator)

This row keeps the arithmetic: every product and every turn steps, every
construction from an axis and a reference squares, and nothing measures a
frame (`keeps_its_bits`, `Repair` and `measured_frame` go; a held axis is
divided by its length, always). `Reflection` moves to geom-core. The doors
from twelve numbers are
`no-door-takes-twelve-numbers-as-a-rigid-motion`, stacked on it.

The lane's sheet found turns that the list above misses: the two least
turns, `turned`, `spun_toward`, `rotation_then_translation` and
`rotation_about_normalized_axis`. After a stepped product, two frames on
one axis hold different bits in 82% of moves, so every exact comparison of
frame content is traced first.
