---
id: a-boolean-of-a-thin-rod-30-eps-off-a-cone-panics-in-a-debug-build
kind: issue
title: A boolean of a thin rod 30 ε off tangency with a cone panics in a debug build: the march's coverage check stops short and calls it a missed meeting
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`ssi::march_cone_ruled`'s debug assertion on `ruling::coverage`
(`crates/geom-brep/src/ssi.rs:4096`) fires on plain solids at ε 1e-9. The
check exists in debug builds alone, and **it is a false alarm**: with it
off, the section and the bodies are right. Found and measured by 10120's
reviewer (2026-12-23), on main too.

## The pose

`K` and `rod` of
`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`, inside
that file:

```rust
let (q, n, g) = tangency();
let (theta, r, delta) = (0.6_f64, 0.05_f64, 30.0_f64);
let axis = Vec3::unit_z() * theta.cos() + g * theta.sin();
let (kb, _) = k(tol); // ε 1e-9
let (rb, _) = rod(q - n * (r + delta * tol.eps()), axis, 1.0, r, 2.5, tol);
let _ = topo::union(&kb, &rb, tol);
```

Union, intersection and difference each panic in a debug build. With
geom-brep's assertions off, each builds, passes tier 3, and measures
within 2.3e-9 of the chord oracle, which allows 2.7e-8.

## How wide

- Assertion on, 30 and 100 ε off, 62 of 143 poses run: 8 panic of the 42
  that reach the carry. All 8 have r = 0.05 and a rod turned in the
  tangent plane (θ 0.6 or 1.2), at half-angles 20°, 45° and 70°. None at
  r = 0.2 or θ = 0.
- Assertion off, 540 poses: no carried section misses an arc, at
  3,000,000 true points a pose.

## Why

Two arcs run within 1e-5 to 1e-4 of each other beside a ruling that is
tangent to the rod, and the tubes there are 6.5e-6 wide. The walk halves
its cell until it stops at the cell budget or at depth 30 (cells 9e-11 to
1.9e-7 wide), and the check reports a stop as a meeting outside every
tube. That the root enclosure is what can't get under the tube's width
is inferred, not measured.

This is the shape of
`sectcone/the-debug-coverage-runs-out-of-cells-beside-a-crossing-near-the-generator-at-1e-12`,
which raised the budget to 1024 cells a box. A larger budget does not
reach the depth stop.

## Where it stands

The false alarm is gone. A walk that stops short says so
(`ruling::Uncovered::Short`, `crates/geom-brep/src/pair_section/ruling.rs`) and
the assertion fires only on a meeting that is proved to lie in no tube
(`Uncovered::Missed`). A pair that can be read on either wall's rulings is read
on the narrower one first and on the other where that stops short
(`coverage_of_either`); beside a cone the narrower is the rod. **On this pose
both stop short**, each with its cells spent (1024 for each of 1253 tube
boxes). The section carries, and the union, the intersection and the
difference build in a debug build, pass tier 3 and measure within four times
the chord oracle's error.

What is left:

- **A check that stops short on both walls is silent.** Nothing tells a debug
  run that its section went unchecked, or how often that happens.
- **It is slow.** The pose spends both walks' cells at every march: 209 s for
  one section unoptimised, and 34 min for the three Booleans at `opt-level` 1,
  too long for a row.

## Done when

- This pose's coverage closes, or one that stops short on both walls is
  counted or reported somewhere that a run of the suites reads.
- The three Booleans above are a row. The section alone is one
  (`a_thin_rod_beside_a_cones_tangency_carries`,
  `crates/geom-brep/src/pair_section.rs`).
