---
id: main-red-two-source-gates-read-part-distances-knots
kind: issue
title: main red: two source gates refuse the knot readers that part_distance.rs gained
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`scripts/run-gates.sh` fails on main at `e8d662c96`, and the line is still
there at `d626a2cfc`:

- `breakpoints-by-hand.sh`: `crates/topo/src/clearance/part_distance.rs`,
  `let mut ends = knots.knots().to_vec()`, a spline's breakpoints
  collected by hand, where `knots.breakpoints()` is their home.
- `knots-f64-interim.sh`: `crates/topo` went from 34 readers of the
  interim `f64` knots to 36.

The line came with `814716a65` ("topo: a head out of a side that is a
point is searched for cell by cell"). Found by `doors/author-a-sweep`,
which touches nothing in `crates/topo`.
