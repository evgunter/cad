---
id: a-cone-wedge-does-not-hollow-at-interval
kind: issue
title: A conical wedge (sf2b's quarter turn, shell7's three-quarter frustum) does not hollow at Interval: a face's inward offset reads an undecided enclosure about +-0.155
status: open
opened: 2026-12-03
priority: P2
cost: M
---


Found by EMBEDCHART's `embedchart/fold-back`, building its body rows at both scalars.

## What happens

The meridian `(0, 0)`, `(r0, 0)`, `(r1, h)`, `(0, h)` revolved a part turn about `y` and shelled `t` builds at `f64` and refuses at `Interval` in `topo::shell` (`crates/topo/src/shell.rs`), `ShellError::Face`:

> a face could not be offset inward: whether the offset face and its edges land where they should is undecided: enclosure [-1.5528823729986216e-1, 1.5528823729986216e-1] cannot be classified against the ambiguity band (1e-9, 1e-8).

Both shapes the unit reads refuse so, as stated and off the dyadic grid (each dimension times 1.1, the turn times 1.03):
- `sf2b_r2_probes`' wedge: `r0 = 4/64`, `r1 = 2/64`, `h = 8/64`, a quarter turn, `t = 1/128`;
- `shell7_seam_corner`'s frustum: `r0 = 1`, `r1 = 0.5`, `h = 2`, three quarters of a turn, `t = 0.05`.

Each cavity's meridian caps lie off the axis, so each meets the cavity's cone in a hyperbola, a rational quadratic; an enclosure the width of the whole wedge suggests that arc read at a wide parameter (`work/nurbs/nurbs-curve-interval-eval-loses-the-partition-of-unity-over-a-wide-t.md`), not traced.

## Pinned

`crates/sweep/tests/a_cone_cavitys_cap_holds_across_its_hyperbola.rs` (`caps_hold`) asserts this refusal for both shapes, so the row goes red the day the hollow builds at `Interval`; it then owes the cap × cone rows at `Interval` in the five poses.
