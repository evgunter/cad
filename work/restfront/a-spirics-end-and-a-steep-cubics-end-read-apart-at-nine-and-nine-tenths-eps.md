---
id: a-spirics-end-and-a-steep-cubics-end-read-apart-at-nine-and-nine-tenths-eps
kind: issue
title: One drawn pair at the least eps, a spiric's end against a cubic of very uneven weights, reads apart at 9.90 eps
status: open
opened: 2026-12-26
priority: P3
---

Found by the review of PR 11567: one of 12,510 drawn pairs at ε 1.37e-12. A
spiric's end stands 9.90 ε from the end of a rational cubic, and
`geom_brep::curve_pair::apart_past_ends` calls the two apart, where a band of
ε to 10ε must refuse. None was seen at 1e-9 (17,147 draws) or 1e-6 (22,076),
and none within ε. The probe is not in the tree (its seed 77001, draw 3150).

The cubic's weights there are 3.2 and 0.0045, and one ulp of the parameter
moves the point by about ε. So it is likely the evaluation's own rounding at
`f64`, not shown.

**What would close it:** the walk (`crates/geom-brep/src/curve_pair/beside.rs`)
charges what its evaluation rounds, as the control nets do, or a row says why
it cannot.
