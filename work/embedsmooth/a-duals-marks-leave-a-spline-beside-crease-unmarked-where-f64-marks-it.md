---
id: a-duals-marks-leave-a-spline-beside-crease-unmarked-where-f64-marks-it
kind: issue
title: A dual's contact marks leave a crease beside a spline face Unmarked where f64 marks it: the dual walks with no lane
status: open
opened: 2026-12-15
priority: P2
cost: M
---


## What

Check 4's walk beside a spline face carries a crease's sign across its
spans only with a NURBS lane: `crates/topo/src/edge_wedge.rs:86` walks
`bounded_by(T::nurbs_lane())`, and a walk with no lane leaves every
spline-beside span at `WedgeRung::Span`, unmarked. `f64`, `Interval`,
`Probe` and `Sym` hold the certified lane; a `Dual` holds none
(`crates/topo/src/props.rs:9541`, "A dual does not certify (DL1), so it
has no lane"). So since PR 9344 the dual's marks door
(`contact_marks_structural`, `crates/topo/src/validate.rs:8215`) leaves
a crease beside a spline face `Unmarked` where the `f64` door marks it
`Transverse` and classes it `Crease`. Before 9344 both left it unmarked.

The dual-parity rows (`editor-core` `m10_di_dual_corpus`,
`r1_dual_probes`, `r2_m10_di_probes`) pass at 9344's head: none of them
compares marks on a spline-walled body at a dual. Their one spline
document, `loft_prism`, is refused at the dual by check 7's closed form
before its marks are read.

## Owed

Either give the dual the lane for this read alone (its turn is a bound
read at `f64` from the chart and entered with `from_computed`, which
certifies nothing about the tangent channel), or pin that a dual's marks
say less beside a spline face, as its structural door already says less
at check 7. Which one is a DL1 question. Then add a row comparing the two
scalars' marks on a lofted body.

2026-12-25: `Real::from_computed` answers at `T::Value`, so entering that
bound with it at a dual, the first route above, does not compile.
