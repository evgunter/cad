---
id: arm-decides-over-is-asked-by-one-site-and-floors-at-a-hand-written-metre
kind: issue
title: Arm::decides_over claims every angle site asks it; one does, and that one floors its arm at a hand-written 1 m
status: closed
opened: 2026-11-30
closed: 2026-12-02
priority: P2
refs: [7922, 8013]
branch: formwords/unobservable-over-the-box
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

**Closed (formwords/unobservable-over-the-box).** The unobservable
report no longer floors its lever at a hand-written metre, and no longer
asks `Arm::decides_over`. A verdict about a pose consumes no extent, so
the report decides it over the session box's diameter, `2√3·E`, read
from above (`Arm::over_the_session_box`, the box's reach about its own
far corner through `session_box_reach_from`), wherever the pose stands:
any point a reader reads of an in-box pose is within that of any in-box
point or line.
- A slide moves every point by `by` times its tilt's sine, and `by`
  ranges over the diameter: levered once, axis and plane alike.
- A spin is levered twice, since a half-turn doubles a tilt: the
  pose-move spin, and the value spin's own lever in
  `spin_moves_nothing` (twice the copy's reach and the line's distance).
- A spin's positional verdict, a point on the line, decides twice the
  offset (`coset::spun_in_place`), since a half-turn moves a point `δ`
  off the line by `2δ`: the pose-move spin's and `round_about`'s.
- `Arm::decides_over` is now asked by the chart (`Chart::read_as`) and a
  datum's reader (`DatumChart::decided`) alone, and its doc says so.

The `BelowZeroBand` recourse half: a datum whose poses all stand at the
origin mints its turn over the session box, so it never meets the zero
band at its own node, and its readers decide nothing below the band's
zero. A chart over a zero arm (`Chart::read_as`) still refuses
`BelowZeroBand`. Its wording, "what the turn carries is smaller than the
tolerance can see", replaces "the mated parts", which was false for a
datum's reader. That is fixed in PR 8013
(`formwords/chart-past-rounding-reach`).

Rows (`intent_s3_c_mates`, at `ε` 1e-6, 1e-9 and 1e-12):
- `a_spin_about_a_slightly_tilted_line_is_decided_over_the_box_wherever_it_stands`:
  at the origin and at `(500, 400, −300)`, a half-turn about a line
  `0.8ε/2D` off an axis is named and one `ε/4000` off is not; an axis
  spun about itself is named. Red with the spin levered once, and red
  under a lever of `2(√3·E + |p|)`.
- `a_spin_about_a_parallel_line_moves_its_pose_by_twice_the_offset`: a
  line `0.75ε` across is not named, `0.4ε` is. Red undoubled.
- `a_slide_along_a_tilted_direction_is_decided_over_the_box`: a plane and
  an axis, at both places, slid along a direction `ε/2500` out of them
  are not named, `ε/10⁴` are. Red under the box's reach about the pose.
- `a_round_pins_spin_is_decided_over_twice_its_reach`: a cylinder's spin
  value centred and square is named; `0.75ε` off its line or tilted
  `0.6ε` it is not; tilted `0.3ε` it is. Red with the value spin levered
  once, and red undoubled.
- `a_number_that_moves_nothing_is_reported`: still holds.
