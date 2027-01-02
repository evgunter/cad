---
id: a-thin-loops-sharp-end-gives-the-section-a-second-closed-branch
kind: issue
title: A thin loop's sharp end gives the section a second closed branch, certified and off the curve
status: closed
opened: 2026-12-27
closed: 2027-01-02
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
`519407401c`, M1; counts at `ddc76748ce`, N4). Of its strips main does it on 4 of 384
at ε 1e-6, 3 of 432 at 1e-9 and 2 of 432 at the least ε, and on 2 of 96 walls at 1e-6. **Whether a body shows it is not known, and it is P0 if one does.**

## Its poses

Two that main answers rightly, and that gave a second branch when the settle's
correction was taken as the shortest in metres (`march.rs`, `settle`). Main's own
are listed after the row.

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

**Main's own**, in the review's names: `k` the chart's stretch, `h` the bulge, `v` the
long axis, then the rod's radius, its depth in ε and its axis, and the branches' lengths.
The review did not trace each extra loop against the true curve.

```
1e-6  k30  h0.4  v r 0.02 depth 10000 y   0.112, 1.265 m
1e-6  k30  h0.1  v r 0.2  depth 1000  y   5 loops, 0.170 to 0.800 m
1e-6  k30  h0.1  v r 0.2  depth 10000 y   0.326, 2.535 m
1e-6  k100 h0.02 v r 0.2  depth 1000  y   8 loops, 0.209 to 1.789 m
1e-9  k30  h0.02 v r 0.02 depth 10000 y   0.005, 0.179 m
1e-9  k100 h0.02 v r 0.02 depth 1000  y   0.004, 0.057 m
1e-9  k100 h0.02 v r 0.2  depth 10000 y   4 loops, 0.013 to 0.179 m
1e-6  wall 2 m square, v knots [0, 100], r 0.005 depth 1000 along x   5 loops
1e-6  the same wall, r 0.02 depth 30 along x                          3 loops
```

## To find

Where the march closes early: `march`'s closure (`MarchRead::ClosureReturn` on
`h - |x - x0|`, then the closure tangent) and `Banked::closed_loops`, which marches
each seed not already on a branch.

## Closed (2027-01-02)

**Cured by PR 11720** (`7fd72b72bdc`, SECTARMS), which rewrote how a march reads its
return (`ssi::march`'s `meeting`), for a fault of its own
(`work/sectarms/a-march-over-its-seed-goes-round-again.md`).

**The cause, traced before that.** The march read "back at the seed" as a sample within a
step of it, and compared the two directions in the chart's units. On a thin loop the
other side passes within a step, and on a stretched chart the two opposed directions
could read as alike. So the title and the text above are wrong in one point: the extra
branch is **on the curve**. It goes from the seed round one tip and back over itself, and
does not close across the loop, which is why the certificate passed it.

**Counted on main `7be8f2974de`**: 1,152 rods grazing strips and walls stretched 3 to 100
times, along the long way and across it, at 1e-6 and 1e-9. No closed answer is anything
but the one true loop, by its extents. On main `86def8c49dd`, over those and the least ε,
26 of 798 closed answers were not.
`geom-brep::all a_thin_loop_is_one_branch` holds six of the poses, and passes at the
three ε.

**No body showed it.** On main `86def8c49dd`, 108 rods grazing a lofted wall at each of the
three ε, joined, met and cut: each built with the right volume or refused. The walls with
knots over `[0, 100]` were not built as bodies.
