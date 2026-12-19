---
id: the-projectors-the-refinement-loop-and-the-tube-ladder-stop-on-their-own-progress
kind: unit
title: the projectors, the certificate's refinement loop and the tube ladder stop on their own progress
status: closed
opened: 2026-12-12
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/loop-stops
refs: [9022]
closed: 2026-12-19
pr: 9446
---


From the state three designers agreed in ten rounds on where an iteration stops (`[ev]` PR 9022; rounds in `work/oneround/log.md`, 2026-12-11 and 2026-12-12). Built on that recommendation; it merges after Ev answers PR 9022.

## The state

- **The projectors.** The chart certificate's foot (a sample point projected onto a face, "limb 1") and `geom`'s curve projector stop on their own progress (Newton's iterates stop improving), not at the absolute `PROJECT_EPS_POINT` (1e-13 m, `crates/geom/src/projection_policy.rs`), which is under one float spacing past 512 m. What is accepted is still decided by the band.
- **The certificate's refinement loop** (`ssi::refine::refine_by_certificate`) **and the one-arc tube ladder** stop on the stall rule the loop already computes (`ResidualTrend::Stalled`, `stopped_falling`), where today they run on to their caps while reporting "Stalled" (8 to 10 s on far rows, a designer's measurement).
- **Refinement's stalled story** (`STEP_BUDGET_FLOOR_RECOURSE`, `crates/geom-brep/src/ssi.rs`) names the stall and the last resort and drops "it is the arithmetic's floor, not the geometry's size", a cause inferred from two rounds and not shown.
- No `Interval` reading is added to any loop, and no number standing for rounding.

The foot row `work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md` closes by the projector's stop, not by a count of spacings: the lane says in its PR what that row's pose does on the head and updates the row.

## Shared ground

`crates/geom-brep/src/ssi/refine.rs` and `ssi.rs` are SSIARITH's and SSIEDGE's; SSIARITH has a row in review on the tube ladder (`an-r3-tube-no-rung-makes-a-graph-is-never-refined`). The lane reads that row's PR before touching the ladder and says in its own PR how the two meet.

## Done when

Counts of what moves, base against head, at ε 2e-13, 1e-12, 1e-9 and 1e-6: rows that certify, refuse, and how long the far rows take. A designer's run found the foot's stop certifies 20 rows that refuse today and loses none; the refinement loop's change was never run. A class of valid bodies that newly refuses is reported to the orchestrator before the push.

## Tier

M, a single FULL review on Fable 5.2 (stop rules change in three loops; one was never measured).

## Closed

Landed by PR 9446 (merged 2026-12-19 as `09d0cba289`), after a single review, a design round (two designers, agreed after round 4) and two delta reads. The projectors hold no tolerance, and one door (`stopped_foot`) reads a run's best iterate. Filed from its reviews: `a-spline-gaps-upper-bound-past-the-band-refuses-as-a-definite-evidence-miss` and `the-doors-per-coordinate-reading-admits-an-in-plane-residual-of-eps-over-sin-theta-on-a-skewed-chart`.
