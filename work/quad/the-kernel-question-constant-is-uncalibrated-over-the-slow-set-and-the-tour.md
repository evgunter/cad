---
id: the-kernel-question-constant-is-uncalibrated-over-the-slow-set-and-the-tour
kind: issue
title: KERNEL_QUESTION_WORK was never calibrated over the slow set and the tour, and nothing re-measures it
status: open
opened: 2026-11-30
priority: P2
cost: M
---

## What

`geom_brep::props::quad::KERNEL_QUESTION_WORK` (64e6) is the budget of
every kernel question (the validity gate's signs, a boolean's decisions,
`classify_shells`). PR 7884 calibrated it by logging every question's
spend over the fast set (`--profile ci`) of geom-brep, topo, step-import
and sweep at ε 1e-9 and 1e-12, and against the costliest resolving
question it could name (the acceptance torus, 23,558,400 units). The
slow set and the tour were never measured: the run that began them
crashed on a defect fixed in the same PR, and was not repeated.

A question run to the constant is not cheap: on the 9×9 conic torus a
walk spent to 64e6 takes about 80 s (debug-free release, one thread), so
a gate whose sign does not settle early pays that per question.

## What a fix does

1. Log spend per question (the uncommitted logging the PR describes:
   one line per `walk_set` exit with the budget, spent and stop) over the
   slow set and `demos/tour` at ε 1e-9 and 1e-12, and record the
   costliest resolving question and the costliest refused one.
2. Re-state the constant from that, or record why 64e6 stands.
3. A guard or a register that re-measures it: a row that names the
   costliest question the corpus holds and asserts it resolves within
   some stated fraction of the constant, so a change that pushes the
   corpus toward the constant is seen at the PR rather than as a slow
   nightly.

**2026-12-23, two questions the constant stops short (`sectarms/first-reading-unbudgeted`).** At ε 1e-12, asked `pinned_resolution` (1024·ε) within 64e6 units past the reading, the loft prism ∪ a ball across its flat wall reads ± 2.30e-8 m³ and across two close arcs ± 4.50e-8 m³, both `Wall`; four times the constant meets the resolution on both, in about 48 s each (opt-level 1, a shared four-core box). The rows are `sweep`'s `a_partner_across_a_lofted_wall_is_joined_on_its_section_value` (`WALLED`). At 1e-9 and 1e-6 every run of theirs meets it.
