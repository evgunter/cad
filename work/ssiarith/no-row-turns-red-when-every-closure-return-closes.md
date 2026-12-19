---
id: no-row-turns-red-when-every-closure-return-closes
kind: issue
title: ssi/march: no row turns red when every closure return closes, so the closure tangent's refusal of a crossing is untested end to end
status: open
opened: 2026-12-17
priority: P3
cost: M
---


Filed by SECTCONE's lantern-weld lane (PR 9518), from its review.

## What

PR 9518 has the march (`geom_brep::ssi::march`, "the closure pair",
`returned`) read an `ssi_closure_return` margin in the escalation band
as a return. Its safety argument is that every return is then read by
the closure tangent (`ssi_closure_tangent`, which refuses a crossing as
`SsiError::SelfCrossingLocus`), and the closed loop by limb 3 of the
certificate. Nothing in `geom-brep`'s suite depends on the first of
those: the review ran a mutant in which every return closes, and the
suite stayed green. `tests/m5_pr7_ssi.rs`
`the_closure_tangent_arm_that_refuses_a_cusp_or_crossing` says so
itself: its Zero and Negative arms are exercised at the predicate only,
since no fixture's trace returns running another way than it left.

## Done when

A fast march-level row turns red under the "close every return"
mutant: a loop whose return lands near its seed while the closure
tangent must refuse a crossing, or, for the parallel near-pass the
tangent cannot see, a branch that limb 3 must refuse. The reviewer's
note: a parallel near-pass fixture needs a locus wound twice on a
cylinder, cone or torus, so that the trace comes back within a step of
its seed on its other winding.
