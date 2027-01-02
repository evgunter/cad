---
id: a-ray-beside-a-ruling-panics-where-a-circle-is-started-at-a-point-off-it
kind: issue
title: A ray all but along a turned cylinder's ruling panics in a debug build, where a circle's start is handed a point that is not on it
status: closed
opened: 2026-12-26
priority: P1
closed: 2026-12-29
---

Found by the second review of PR 11018 (its NOTE 5), on main at 21697ef9adb and on
that PR alike, at ε 1.37e-12. `RuledFaceRegion::parallel`
(`crates/topo/src/ruled_region.rs`) starts a circle at a point
(`SurfaceCurve::starting_at`, `crates/geom-brep/src/curve_pair/on_surface.rs`),
and the point is not on the circle: "a circle's start is a point the caller holds
on it". It is a `debug_assert`, so a release build goes on with a circle started
where the point is not.

**The body**, a cut rod turned off the axes:

```rust
let mv = |b, m: Affine3<f64>| topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol)).unwrap();
let cutter = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-4.0, 0.5), tol);
let cutter = mv(&cutter, Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), -0.4));
let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7);
let m = Affine3::from_parts(m.linear, m.translation + Vec3::new(0.3, -0.45, 0.6));
// A rod of radius 0.5 from z = -1 to 2, cut by the turned brick, and moved.
let body = mv(&intersect(rod, cutter), m);
```

**The rays**, cast by `topo::test_support::ray_counts` from advance -50, any face:

- on both builds, from (0.5233979016745746, -0.14466155825179958,
  0.06450997843046875) along (0.3947397982093791, -0.07139249941315846,
  0.9160150668723526). It panics from advance -1.9989830822538444e-7 too.
- on main alone, from (-0.3673502673366664, -0.6750453749088152,
  0.10527452821101589) along (0.3947397982466789, -0.0713924994541593,
  0.9160150668530836). PR 11018 sets this one aside first.

Not traced further, and not known from a whole point.

## Done

When both rays are read or set aside with no panic, as a row.

## What it was (2026-12-29)

One fault with `a-ray-just-off-a-cylinders-ruling-counts-a-crossing-far-off-the-body`, and one cure. The ray
meets the wall again 6e9 m away. The circle through that point is on the wall, and the point's own foot is
more than 1e-6 m off it by rounding. No trim is asked of such a root now. The rod has to be one that is spun, with
a wall that goes all the way round: an extruded one, in two walls, did not panic.
