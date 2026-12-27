---
id: a-thin-loops-sharp-end-gives-the-section-a-second-closed-branch
kind: issue
title: A thin loop's sharp end gives the section a second closed branch, certified and off the curve
status: open
opened: 2026-12-27
priority: P1
cost: H
---

**A wrong answer on main**, at the section's door
(`ImplicitSection::of(..)?.all()`). A rod grazes a bulge of a wall and meets it in
one thin closed curve. For some poses the section gives that curve and a second
closed branch, which runs along one end of the thin loop and closes early across
it. The second passes the certificate, being within ε of both surfaces, and stands
up to 41 ε off the curve.

The review of PR 11815 found it (`review/settle-idle-rule/report.md` at
`519407401c`, M1). Of its poses main does it on 36 of 384 at ε 1e-6 and 4 of 432 at
1e-9. **Whether a body shows it is not known, and it is P0 if one does.**

## Its poses

Two that main answers rightly, and that gave a second branch when the settle's
correction was taken as the shortest in metres (`march.rs`, `settle`). Main's own
poses are others and are not listed in the report: find them first, by its grid.

- A strip 2 m by 1/15 m with unit knots, a rod of radius 0.2 along `y`, 0.01 m deep,
  ε 1e-6: a second branch of 0.19 m, up to 15.6 ε off. The row below.
- A wall 2 m square, its `v` knots over `[0, 30]`, a rod of radius 0.02 along `y`,
  1000 ε deep, ε 1e-6: a second of 0.1076 m, 41 ε off.

```rust
/// A rod grazing a bulge on a long thin strip meets it in one closed curve.
/// ε 1e-6; the strip is 2 m by 1/15 m, its chart 30 times longer one way.
#[test]
fn a_rod_grazing_a_long_strip_meets_it_in_one_loop() {
    let band = Band::linear(Tol::witness()).unwrap();
    let e = band.zero();
    let control = (0..3u32)
        .flat_map(|i| (0..3u32).map(move |j| (i, j)))
        .map(|(i, j)| {
            let z = if (i, j) == (1, 1) { 0.6 } else { 0.2 };
            Point3::new((1.0 - f64::from(j)) / 30.0, f64::from(i) - 1.0, z)
        })
        .collect();
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let wall = NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap();
    let top = wall.eval(0.5, 0.5);
    let (r, depth) = (0.2, 1e4 * e);
    let rod = Surface::Cylinder {
        frame: Frame::new(
            Point3::new(top.x, top.y, top.z + r - depth),
            Vec3::unit_y(),
            Vec3::unit_z(),
        ),
        radius: Radius::fixture(r, Tol::witness()),
    };
    let domain = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.3),
        half_extent: 4.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let found = ImplicitSection::of(&rod, &wall, domain, band)
        .and_then(|s| s.all())
        .unwrap();
    assert_eq!(found.branches.len(), 1);
}
```

## To find

Where the march closes early: `march`'s closure (`MarchRead::ClosureReturn` on
`h - |x - x0|`, then the closure tangent) and `Banked::closed_loops`, which marches
each seed not already on a branch.
