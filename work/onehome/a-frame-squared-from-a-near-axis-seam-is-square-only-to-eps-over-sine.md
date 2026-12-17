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
