---
id: the-viewer-has-no-member-budget-door
kind: issue
title: viewer: a check whose recourse is 'raise the evaluation's member budget' has no door to do it
status: open
opened: 2026-11-22
priority: P2
cost: M
design: true
---

Owed by the decided offer design (Ev, #7341). `coincide::Recourse::MemberBudget` is a typed recourse that names an evaluation option, not a `DocEdit`. The viewer has no door to it: `grep member_budget crates/viewer/src` finds nothing. Until it has one, the offers function shows this act in plain words with no control, and this row retires that arm. The open question is whether a session's member budget is a viewer setting, a per-run option, or document data. (OFFER orchestrator)

## Read 2026-12-26 (nothing run)

Where the run's budget comes from today: `evalseam.rs`, `options`, builds the
viewer's `EvalOptions` with `..EvalOptions::default()`, so the session has no
value of its own to raise. `scene.rs` also evaluates at
`EvalOptions::default()`. In the kernel the budget is a field of
`EvalOptions` and of `Stop` (`editor-core/src/eval/mod.rs`), both defaulting
to `DEFAULT_MEMBER_BUDGET`, and is captured per call in Python
(`evaluate`'s `member_budget=`). So a viewer setting or a per-run option has a
kernel field to land in, and `evalseam::options` is where it would be passed.
The scope question the row asks is still open.
