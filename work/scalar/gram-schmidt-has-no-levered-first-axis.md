---
id: gram-schmidt-has-no-levered-first-axis
kind: issue
title: RigidMotion::gram_schmidt has no levered first axis, so a caller whose kept axis is not a length folds the lever into the vector
status: open
priority: P3
opened: 2026-12-13
---


## What

`crates/geom-core/src/linalg/rigid_motion.rs` `RigidMotion::gram_schmidt` decides its first axis through `UnitVec3::new`, so the length decided is the vector's own norm, and the band is a length. When the kept axis is not a length, a caller has to fold a lever into the vector itself before the call, and the direction it gets back is then a function of the scaled vector rather than of its own.

The first such caller is `crates/mesh/src/planar.rs` `chart_frame` (PR 9073, CHORD). Its normal is a Newell sum, which is an area. It passes `normal_sum / far_d2.sqrt()`, a width, so that the band decides a length. The division rounds each component, which moved the normal's bits by ulps on ordinary inputs; the review of PR 9073 traced the two moved pinned meshes in `crates/mesh/tests/route_rows.rs` to it.

`UnitVec3::levered` (`crates/geom-core/src/linalg/unit_vec.rs`) is the existing levered door, but it is for dimensionless vectors (it decides |v|·arm), so it does not fit an area. A `gram_schmidt` door that takes the scale its first axis's length is decided at, or a `UnitVec3` constructor that decides `|v|·s` while normalizing `v` itself (shape: `UnitVec3::new_scaled`), would let `chart_frame` decide the width and keep the direction a function of the Newell sum alone.

Cost is small: one door, plus re-spelling `chart_frame`'s call. The obligation is the K funnel's: the margin recorded would be the scaled length.
