---
id: a-frame-squared-from-a-near-axis-seam-is-square-only-to-eps-over-sine
kind: issue
title: A frame squared from a seam leaning near its axis is square only to ε/sin, past the rigid motion's 16ε floor
status: open
opened: 2026-12-01
priority: P2
cost: C
refs: [curve3-circle-squares-its-callers-frame]
---



## What

`RigidMotion::squared_about` (`crates/geom-core/src/linalg/rigid_motion.rs:1309`) squares a reference against a held axis in one Gram–Schmidt pass, `u − w(w·u)` normalized. `RigidMotion::squared` (`:1278`) and `squared_about_stated` (`:1335`) reach it, and through them `Frame::new`. One pass leaves `|u·w|` about `ε / sin(u, w)`. So a frame stated from a reference leaning near its axis is not square to the 16ε admission floor (`tolerance::ADMISSION_FLOOR`) that PR 7349's `measured_frame` and `check_rigid` (`:1811`) hold a `RigidMotion` to.

The measured case is geom-brep's `intersect_table::a_cones_tilted_seam_serves_its_circles_in_their_planes`. Its cone is stated through `Frame::new` with the seam leaning along the axis by `tilt`, and its stored frame reads:

| tilt | `|u_ref · axis|` of the stored frame |
|---|---|
| 1e-6 | 1.6e-18 |
| 0.9 | 3.4e-16 |
| 0.995 | 1.5e-15, about 6.6ε |
| −0.999999 | 9.2e-14, about 400ε |

Only the last is past the 16ε floor; at 0.995 the defect is still under it, and it grows as `ε / sin`.

Until PR 7935 and its geom-brep follow-up, each circle cut from such a cone was re-squared through `Curve3::circle`, which hid the defect. Each circle now carries the cone's own frame, moved (`with_origin`). The row was re-stated to pin that, so it no longer pins squareness.

It stays sound. PR 7323's `Frame::rounding` measures the stored frame's defect and charges it. But the type's own invariant is loose by the defect.

## Shape

A second orthogonalization pass in the squaring door ("twice is enough"): re-square `u` against `w` once more after the first normalize. Where the first pass is already square to rounding, the second keeps its bits. A row then states a near-axis reference (tilt −0.999999) and asserts the minted frame within that 16ε floor, with the second pass mutated away to red it.

## 2026-12-18 — the soundness sentence above no longer holds (ONEROUND, PR 9031)

`Frame::rounding` is deleted, and nothing charges a stored frame's
distance from its rotation: a frame is read as that rotation. What holds
the defect now is the mint invariant (`geom_core::RigidMotion`, "The
mint invariant"): every mint stores axes within 8 u of their polar
factor, all three columns, since PR 9031 lowered `measured_frame`'s keep
threshold to an exact Gram test. PR 9006 squares the seam as
`a × (u × a)` and pins every squaring mint against that bound at every
width (`mint_rows::the_squaring_mints_store_a_rotation_at_every_width`),
which the 400ε case above would fail. Whether that closes this row is for
ONEHOME to judge on a re-measure of its table.

## Read 2026-12-26 (nothing run)

Is the one-pass difference form still what a point scalar takes? No.
`square_part` in `crates/geom-core/src/linalg/rigid_motion.rs` is posed as
`a × (x × a)` at a point scalar, and `Axes::squared`, `squared_about`,
`seamed` and `aimed` all reach it through `Axes::seamed_about`. The
`x − a(a·x)` form is kept only at an enclosure scalar. So the `ε / sin`
growth in the table has no source left in these mints; the table itself is
not re-measured. Next step: re-measure the −0.999999 row, and close on it.
