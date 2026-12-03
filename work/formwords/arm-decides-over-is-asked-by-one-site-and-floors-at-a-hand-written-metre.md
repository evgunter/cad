---
id: arm-decides-over-is-asked-by-one-site-and-floors-at-a-hand-written-metre
kind: issue
title: Arm::decides_over claims every angle site asks it; one does, and that one floors its arm at a hand-written 1 m
status: open
opened: 2026-11-30
priority: P2
refs: [7922]
---


`Arm::decides_over` (crates/editor-core/src/mate/coset.rs) is documented as
"Every site that decides an angle over an arm asks this first". Its only caller
is `mate/unobservable.rs`; `Chart::read_as` and
`RigidMotion::least_turn_minted` never ask it. That gap is how an arm of 0
reaches a pole verdict and reads as `Backwards`.

`unobservable.rs::arm_over` floors the arm at `datum.max(1.0)`, a length no
lever source states, while its doc says "at least the band's own zero". Either
make the contract true (the chart asks before its pole verdict, so an arm too
short to see an angle refuses `Unleverable { BelowZeroBand }`) or drop the
claim. `LeverRefusal::BelowZeroBand`'s recourse, "the mated parts are smaller
than the tolerance can see", would be false for a datum. Found by both
designers on the datum pole fork.

## Progress (2026-11-30, `formwords/datum-carriage`)

`Chart::read_as` now asks `decides_over` before its pole verdict, so a chart
over a zero arm refuses `Unleverable { BelowZeroBand }` (a placement's
`MateFault::Unleverable`, a face chart's `FaceChartUnleverable`) instead of
`Backwards`. A datum's reader asks it too (`DatumChart::decided`) and decides
nothing below the band's zero, where the turn moves no point the reader uses.
Still open: `unobservable.rs::arm_over`'s `datum.max(1.0)` floor, which needs
the report's own lever source (what a spin or a slide report is levered over)
rather than a carriage's, and `BelowZeroBand`'s recourse wording.
