---
id: main-red-the-breakpoints-gate-finds-part-distances-knots-collected-by-hand
kind: issue
title: main red: the breakpoints and interim-knot gates find a knot list collected by hand in part_distance.rs
status: open
opened: 2026-12-24
priority: P1
cost: E
---


Hosted `lint (fmt, clippy, gates)` on a merge with main (PR 10385's run
51589220027, 2026-12-24 13:01Z) fails two gates on a line of main:

- `scripts/gates/breakpoints-by-hand.sh`:
  `crates/topo/src/clearance/part_distance.rs:2635`,
  `let mut ends = knots.knots().to_vec()`. The one home is
  `Knots::breakpoints` / `KnotVector::breakpoints`.
- `scripts/gates/knots-f64-interim.sh`: `ROSE crates/topo: 34 -> 36`.

The line came with 814716a657 (EMBED, PR 10484), which also brought
`main-red-a-head-from-a-point-side-costs-eleven-seconds`. The PR it was seen
on does not touch the file.

Done when both gates pass on main, by reading the breakpoints at their
home and not by raising a count.
