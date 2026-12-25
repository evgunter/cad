---
id: a-spline-walls-boundary-length-is-lifted-after-it-is-rounded
kind: issue
title: A spline wall's boundary length bound is formed at the walk's scalar and then lifted, so it can fall short by an ulp of itself
status: open
opened: 2026-12-25
priority: P3
cost: E
---



`topo`'s `carrier_metric_length` (`crates/topo/src/props/quad_lane.rs`) is
documented as a certified upper bound on a trim carrier's length. It forms
its terms at the body's scalar and lifts what comes out: a line's `|dir|` and
`t1 − t0`, a circle's `t1 − t0`, and each leg of a spline's control polygon.
At `f64` each is a rounded number, and the interval arithmetic that follows
starts from it as a point. So the bound can fall short of the length by about
an ulp of itself.

**What it reaches.** The bound is multiplied by an envelope to pad a described
spline face's flux and area (`Σ L·envelope`), and is the lever of its extent
gate. The pad is then short by an ulp of the pad, which is far under the
enclosure's other rounding. No wrong answer is known.

**Fix.** Lift the stored numbers first, and form the lengths at `Interval`, as
`length_bound` in the same file does for the other lanes.

**Done when** no term of the bound is formed before it is lifted.

Found by reading, in PR 11180.
