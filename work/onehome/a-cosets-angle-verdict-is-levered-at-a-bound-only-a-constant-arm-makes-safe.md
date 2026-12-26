---
id: a-cosets-angle-verdict-is-levered-at-a-bound-only-a-constant-arm-makes-safe
kind: issue
title: mate::coset's parallel and perpendicular margins are levered at an upper bound, which is sound for a nonzero verdict only because every arm there is one number for the run
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-25
pr: 10934
---


Found by the review of PR 10008. `parallel` and `perpendicular`
(`crates/editor-core/src/mate/coset.rs`) lever a sine or a cosine at an
`f64` arm by `Margin::levered_at`. An arm no shorter than a member's own
settles that member's *zero* verdict; its *nonzero* verdict needs an arm no
longer. Nothing in `coset` says which its caller owes.

**What was tried** (read, over every caller): a member of a box with a
shorter arm than the box's. There is none. The arms are
`Arm::over_the_session_box`, one constant for the run
(`mate/solve.rs`, `mate/unobservable.rs`), and
`unobservable::spin_moves_nothing`'s, which reads an `f64` build. The one
arm that moves with a box, `solve::arm_of`'s, goes to the chart's pole
verdict and not here, where the case can be built:
`a-charts-pole-verdict-over-a-slide-box-is-levered-at-the-boxs-longest-arm`.

**Owed:** `Arm` says that it is one number for the run, or `coset` takes the
two arms that row settles on.

## Settled, 2026-12-25

`coset` takes the two arms: `parallel` and `perpendicular` read the least
arm for a nonzero verdict and the longest for a zero one
(`geom_core::ArmEnds`). Every arm that reaches them is still one number for
the run, so no verdict moves.
