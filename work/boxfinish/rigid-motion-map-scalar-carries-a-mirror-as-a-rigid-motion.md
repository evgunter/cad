---
id: rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion
kind: issue
title: RigidMotion::map_scalar carries each axis through any closure, so a point inversion or a NaN frame is typed as a rigid motion
status: open
opened: 2026-11-28
priority: P2
cost: M
---


Found by PR 7723's review (`boxfinish/review-gather-carries-r1` at
`eeae92770b`, `review_gather_carries_r1.rs`'s
`a_point_inversion_typed_as_a_rigid_motion_reaches_the_gather`), and
confirmed by the gather-carries fix pass.

`geom_core::RigidMotion::map_scalar` (`crates/geom-core/src/linalg/rigid_motion.rs`)
is public and, between two scalars of one witness kind, carries the
origin and each of the three axes `u`, `v`, `w` through the caller's
closure (`UnitVec3::by_construction(d.get().map(&f))`), with no check
that the image is a rotation. So
`RigidMotion::<f64>::identity().map_scalar(|x| -x)` is the point
inversion, an improper map (determinant -1), typed as a rigid motion;
and `map_scalar(|x| x * f64::NAN)` is a frame of NaNs. Every door that
takes a `RigidMotion` as "an isometry by type" (`FinishedBody::moved`,
`topo::Assembled::graft_finished`, the `⊔`) accepts them.

Which reviewer was right: the one who read the type as closed to a
mirror (private fields, `w` a cross product at the mints) read the
mints correctly; `map_scalar` is not a mint and carries `w` as given,
so the type is not closed. Measured: the gather carries the inversion's
image finished (it is finite, so the session box passes), where the
derived finish of the same aggregate refuses `PoisonedSurfaceDatum` on
every moved face (measured at `4206b45f39`). The NaN frame no longer
reaches a finished body: on main since the box-region rework the session
box refuses a moved image whose points are no finite number (row
`a_move_refuses_an_image_whose_reach_is_not_a_number`, PR 7723). The
inversion still does.

What would close it: `map_scalar` between scalars of one kind restricted
to the conversions its doc names (a lift that keeps each value), or
returning the image only through a mint that reads it as a rotation.
Its callers are the lane conversions; whether any needs an arbitrary
closure is not measured. (gather-carries lane)
