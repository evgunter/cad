---
id: unitvec3-map-scalar-takes-any-closure-so-a-witness-can-be-scaled-off-unit
kind: issue
title: UnitVec3::map_scalar takes any closure, so a caller can carry a unit direction off unit (a closure is no lift)
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Found by PR 8364's review (BOXFINISH unit-vec2, 2026-12-05), which
demonstrated the same hole in the new `geom_core::UnitVec2::map_scalar`
(`exact_x().map_scalar(|x| 2.0 * x)` is a witness of length 2;
`|_| 0.0` one of length 0) and closed it there: the plane witness
crosses only by `UnitVec2::lifted::<U: PlaneUnitTarget>()`, a sealed
target list with one sentence per target (`f64`, `Interval`, and
`Dual<T>` for an admitted `T`), no closure.

`UnitVec3::map_scalar<U: Real>(self, f: impl Fn(T) -> U)`
(`crates/geom-core/src/linalg/unit_vec.rs`) is the precedent and the
same hole: within one `Witness` kind it carries `f`'s image unchecked,
so any closure scales the witness off unit. Production callers that
hand it a closure (tests and rows aside):

- `geom::scalar_lift` (`Curve3::map_scalar`'s line arm,
  `dir.map_scalar(f)`), the generic lift every curve crossing reaches;
- `topo::offset_axial` (`axis.dir.map_scalar(iv)`);
- `step_import::signed_zero` (`dir.map_scalar(fold_signed_zero)`) and
  `step_import::on_built` (`dir.map_scalar(Interval::point)`);
- `geom_core::RigidMotion::map_scalar`
  (`crates/geom-core/src/linalg/rigid_motion.rs`), which within one
  `Witness` kind carries every axis as
  `UnitVec3::by_construction(d.get().map(&f))`, `f` any closure, and
  its public wrapper `geom::Frame::map_scalar`
  (`crates/geom/src/frame.rs`): the same hole for a whole frame;
- `geom_core::rigid_motion`'s `d.map_scalar(Interval::from_f64)`.

No `UnitVec2` is reachable through any of these: the plane witness has
no closure crossing, and none of them builds one.

`geom_core::lift::Lift` is sealed because "a closure is no lift"; the
witness's crossing taking `impl Fn` is the one place that rule does
not reach a unit. Not sealed in PR 8364: `Curve3::map_scalar`'s lift
reaches it, so sealing it changes the curve lift's signature across
`geom`, `topo` and `step-import`. Repair shape: the witness crosses by
its own sealed read (the `UnitVec2` shape), and the curve lift hands
it the target, not a closure.
