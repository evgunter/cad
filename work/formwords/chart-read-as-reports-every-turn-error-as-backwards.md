---
id: chart-read-as-reports-every-turn-error-as-backwards
kind: issue
title: Chart::read_as reports Undecided, IllConditioned and ConditioningUndecided as Backwards, naming an orientation to write
status: open
opened: 2026-11-30
priority: P2
---


`Chart::read_as` (crates/editor-core/src/mate/value.rs) maps every
`TurnError` except `NonFinite` to `ChartRefusal::Pole`, which surfaces as
`ChartFault::Backwards`. A turn that is ill-conditioned far from the pole,
undecided, or whose conditioning is undecided therefore names an orientation
to write, which may be the one already written. Each arm should keep its own
refusal. Found by a designer weighing the datum pole fork.
