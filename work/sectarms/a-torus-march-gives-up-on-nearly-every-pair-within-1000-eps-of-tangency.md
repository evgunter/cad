---
id: a-torus-march-gives-up-on-nearly-every-pair-within-1000-eps-of-tangency
kind: issue
title: The torus march refuses nearly every transverse pair within 1,000 ε of tangency, mostly on its cell budget
status: open
opened: 2026-12-23
priority: P2
cost: H
design: true
---

Found by the critical-gap fork (PR 9892), designer A's sixth report,
2026-12-23, on `analysis/design-fork/selection-form-A` at 7a8871ebb.

446 torus poses that the selection reads transverse were sent through the
SSI doors at ε 1e-6 and 1e-9. Of the 281 within 1,000 ε of tangency, the
march completed one, returned an empty section for two, and refused 278,
mostly `CellBudget`. That holds for plain poses as well as for those near a
fold. So the selection's line between tangent and transverse, at ε and
10 ε, is far finer than what the march can use, and a user meets the
march's refusal.

**To establish first:** whether the two empty sections are right. The
selection calls those pairs transverse, so an empty answer that is wrong
is a wrong answer and P0. Then where the cells go: a section near tangency
is a thin pair of arcs or a small loop, and the budget may be spent
between them.

`work/ssiedge/ssi-the-chart-lane-has-no-near-tangent-pose-decision.md` is
the same neighbourhood for the chart lane.
