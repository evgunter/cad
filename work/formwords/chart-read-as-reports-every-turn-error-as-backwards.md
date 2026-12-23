---
id: chart-read-as-reports-every-turn-error-as-backwards
kind: issue
title: Chart::read_as reports Undecided, IllConditioned and ConditioningUndecided as Backwards, naming an orientation to write
status: closed
opened: 2026-11-30
closed: 2026-12-01
priority: P2
branch: formwords/chart-past-rounding-reach
---


`Chart::read_as` (crates/editor-core/src/mate/value.rs) maps every
`TurnError` except `NonFinite` to `ChartRefusal::Pole`, which surfaces as
`ChartFault::Backwards`. A turn that is ill-conditioned far from the pole,
undecided, or whose conditioning is undecided therefore names an orientation
to write, which may be the one already written. Each arm should keep its own
refusal. Found by a designer weighing the datum pole fork.

**Closed (formwords/chart-past-rounding-reach), with a correction.**
Near the pole, `Undecided`, `IllConditioned` and `ConditioningUndecided`
are the pole band, as `[placement.values]` ratifies it: the band is
where the levered chord is within the run's band, **or** where the
turn's lever on its own two directions passes the rounding reach. There
the recourse, an orientation to write, is true, and they stay
`Backwards`.

The mislabel was a conditioning refusal that no orientation clears.
Even at the orientation nearest the target (`Orientation::toward`),
whose chord from the pole is the longest, the lever `2·arm/chord`
passes the run's rounding reach. That refusal is now
`LeverRefusal::PastRoundingReach { lever, reach }` (`mate/value.rs`
`past_rounding_reach`, through `ChartFault::Unleverable`). It names no
orientation; its recourse is to bring what the turn carries nearer its
origin, or commit a coarser tolerance.

Row: `datum_carriage::a_turn_past_the_rounding_reach_refuses_as_its_lever_naming_no_orientation`.
At `ε` 1e-12 it is red under main's mapping, which reads `Backwards`
naming the identity already written. At 1e-9 and 1e-6 it asserts that
no in-box arm reaches the rounding reach, and the mirror builds there.
