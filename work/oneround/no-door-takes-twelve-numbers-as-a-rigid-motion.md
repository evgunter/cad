---
id: no-door-takes-twelve-numbers-as-a-rigid-motion
kind: unit
title: No door takes twelve numbers as a rigid motion: STEP, the editor's frames and a saved layout hold a construction
status: closed
opened: 2026-12-23
closed: 2026-12-26
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/twelve-numbers
---


The second half of
`a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation`,
cut from it on 2026-12-23, since what follows that unit waits for its
arithmetic alone. The rule is ratified (Ev, PR 9007;
`crates/geom-core/README.md`, "A stored frame"): a motion is made by a
construction, so a mirror, a scale and a shear cannot be spelled.

## The doors, from the lane's sheet (read at `ca18c0256e`)

- `RigidMotion::check_rigid` has four production callers: STEP's
  `placement_built` (an axis and a reference), `Frame::admission_fault`
  (a layout's load and a free move's preview), and `mate/seat.rs`'s
  `unplaced` and `mate/solve.rs`'s `mate_holds`, whose pose was a
  `RigidMotion` until `SolvedPoses` flattened it.
- The viewer's `display::rigid_of` (two callers), and `editor_core::Frame`
  itself: public columns, `Deserialize`, `from_affine`.

## What is built

- STEP builds every placement by `build_axes`. `PlacementReMinted` goes,
  but the snap of a near-identity transform to the identity keeps its
  report, under a name of its own: it moves geometry by up to the
  import's ε, and DESIGN `[import]` asks that such a change is reported.
- `SolvedPoses`, `Seat` and `turn_onto` carry a `RigidMotion`. `Frame`
  goes; the Python `Frame` wraps a `RigidMotion` and reads its columns
  out.
- A saved layout holds `origin`, `axis` and `reference`. An old file's
  frames are each skipped and reported. Saving and loading over and over
  does not drift.
- `check_rigid`, its charge, `NotRigid` and `NonRigidFrame` go, with the
  Python `not_rigid` tag. The suites' door is test-only, asks at the
  band alone, and steps what it admits.

**Tier:** single FULL review (M: a public door goes, and a saved file
changes its form).

## Closed

Built as above, with two things that its review added: every decided mint
asks its origin finite, and
`a-reference-along-its-axis-is-admitted-at-the-least-band-by-its-own-rounding`
lands in the same PR, since the report that hid it goes here. The suites'
door steps what it admits until a step brings it no nearer square.
