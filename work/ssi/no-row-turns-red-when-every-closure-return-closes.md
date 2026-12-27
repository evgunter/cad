---
id: no-row-turns-red-when-every-closure-return-closes
kind: issue
title: ssi/march: no row turns red when every closure return closes, so the closure tangent's refusal of a crossing is untested end to end
status: closed
opened: 2026-12-17
priority: P3
cost: M
closed: 2026-12-27
pr: PRNUM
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

## Closed (PR PRNUM, 2026-12-27)

`ssi::march::tests::a_loop_as_thin_as_the_band_refuses` turns red under the
mutant: a rod grazing a strip, 2 ε deep, meets it in a loop whose other side
stands 8 ε off by the return's margin. The march reads that side as a return,
running the other way, and the closure tangent refuses it
(`SsiError::LocusNearItself`). With every return closed it closes there.

A locus wound twice, whose other winding runs the same way, still has no row.
The return no longer takes a winding for the seed unless it stands in the
band there.
