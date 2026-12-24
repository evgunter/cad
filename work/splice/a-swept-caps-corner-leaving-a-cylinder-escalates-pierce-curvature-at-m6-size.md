---
id: a-swept-caps-corner-leaving-a-cylinder-escalates-pierce-curvature-at-m6-size
kind: issue
title: A swept V groove's cap corner leaving a cylinder escalates PierceCurvature on an M6-sized part, and builds at twice the size
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-thread-cannot-be-authored, main-red-a-rim-arc-beside-a-bent-spline-wall-escalates-pierce-curvature]
---

Found by NEWVERBS's thread probe, 2026-12-23. The harness is
`crates/pncad/examples/thread_probe.rs` on branch `newverbs/thread-probe`
at fbcf956ce6, with every raw output beside it. The part is authored in
metres: a rod of radius 3 mm, a V groove of pitch 1 mm and depth 0.613 mm,
ε 1e-9, release build, debug assertions off.

## What

The tool is `sweep_body` along an interpolated helix with both ends
inside the rod. Four of four such cases (1/4, 1/2, 1 and 3 turns) refuse
`Escalated { decision: PierceCurvature }` from
`bool_pierce_sector_side_curved`, with margins 5.4e-9 to 7.1e-9 in the
band (1e-9, 1e-8). A quarter turn whose tool leaves the rod's end refuses
the same way.

**The same shape at twice the size builds**, as it does at 100 and 1000
times, and at ε 1e-12. So an everyday M6 part refuses on its size alone.
The refusal names no face pair. The corner where the start cap's upper
flank edge leaves the cylinder is inferred, since the case builds without
that corner.

The closed row in `refs` had the same escalation and was put right for
its own pose.

## Done when

The quarter-turn case builds at M6 size, or the refusal names the pair
and the row says why the band is the honest answer there.
