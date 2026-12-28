---
id: main-red-a-far-quadric-pair-escalates-its-step-where-the-row-expects-its-budget
kind: issue
title: main red (slow set): a far quadric pair's march escalates on its step's progress where the row expects the step budget's refusal
status: open
opened: 2026-12-26
priority: P1
---

`geom-brep::all` `m5_pr7_ssi::a_far_quadric_pair_outside_the_box_refuses_by_its_step_budget`
(`crates/geom-brep/tests/m5_pr7_ssi.rs:3054`), a cylinder and a sphere at 1e8 m, expects `SsiError::StepBudget` and reads
`Escalated { decision: StepProgress, .. }`, the progress of a step at 5.37e-9 m in a band of [1e-9, 1e-8].

It fails on main `39e90ddc6f2` at the default ε, and in the same words in a run of the crate's whole slow set on PR 11731's branch. The pair still refuses. Not looked for: which merge turned it, and which refusal is the right one there.
