---
id: a-joint-gap-at-a-fit-is-padded-as-if-the-chart-were-isometric
kind: issue
title: A joint gap one fit could close reads as the body's defect where the chart stretches unevenly
status: closed
opened: 2026-12-23
closed: 2026-12-26
priority: P2
cost: M
pr: 11299
---

`fit_gap_within_allowance` (`crates/topo/src/pcurves/decision.rs`) reads a definite spline joint gap again where a fit stands on the joint: past the band and the fits' allowance it is the body's defect (`PinMiss::Discontinuity`), within them the lane's frontier (`PinMiss::FitGap`). The two sides are not in one measure:

- the gap is a chart displacement, metered by the chart's **largest** stretch (`Margin::metered_sup`);
- the pad is the fits' allowance in the model, one zero threshold each (`FitAllowance::together`).

A fit within its allowance `a` in the model can sit up to `a / inf` away in the chart, which the sup meter reads as `a · sup / inf`. So wherever `sup / inf` is above 1, a gap another admitted fit could close can read `Discontinuity`.

**Both reviewers of PR 9245 found it**, each with a probe that is green when the wrong cause is named:
- R1: `review-probes/admitted-fit-r1-reread-gap-probe.diff` on `scalar/review-admitted-fit-r1`. A chart whose `u` stretch runs from 0.01 at the joint to about 10 at the far side, the predecessor half a zero threshold away in the model.
- R2: `probe_a_closable_gap_at_a_fit_on_a_skewed_chart` in `review-probes/admitted-fit-r2-reread-probes.rs` on `scalar/review-admitted-fit-r2` (`a60089df60`). `S(u, v) = (u + 100·v, v, 0)`, the predecessor 0.9 of a zero threshold away in the model.

**What is wrong is the cause, not a verdict.** Both answers are typed refusals, and main refused these joints as `Discontinuity` before a fit had an arm of its own.

**What the fix has to decide:** the pad where the chart's least stretch over the joint is not proved positive (a skewed or nearly singular chart, or no certified lower bound at this scalar). Scaling the pad by `sup / inf` needs that lower bound; metering the gap in the model instead (`S(entry) - S(prev)`) needs none, but is a different reading from the one `spline_gap_closes` refused by.

Done when each probe above reads `FitGap` or escalates, as a row, and `a_gap_past_every_admitted_fit_is_the_bodys_defect` still reads `Discontinuity`.

**Closed by PR 11299 (2026-12-26).** The gap is the length in the model of the chart's
straight step from the exit to the entry, measured at points of the chart,
so it and the pad are both model lengths, and no lower bound on the stretch
is needed. Both reviewers' charts are rows
(`a_gap_a_fit_could_close_is_not_the_bodys_on_an_uneven_chart`, in
`crates/topo/src/pcurves/slow_side_joint_rows.rs`).
