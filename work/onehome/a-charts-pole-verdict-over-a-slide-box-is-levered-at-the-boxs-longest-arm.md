---
id: a-charts-pole-verdict-over-a-slide-box-is-levered-at-the-boxs-longest-arm
kind: issue
title: A placed copy's pole verdict over a box on its slide is levered at the longest slide's arm, so the box passes a chart that its shortest slides refuse
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-25
pr: 10934
---


Found by the review of PR 10008, which asked whether an arm taken over a
box can pass a verdict that a member's own arm would not. It can, on main,
and without that PR's change.

## The case (measured, ε 1e-9)

`arm_of` (`crates/editor-core/src/mate/solve.rs`) sums the written slides
at their upper bounds, so over a box the arm is the longest member's.
`Chart::read_as` (`crates/editor-core/src/mate/value.rs`) levers the least
turn's pole verdict (`mate_chart_pole`) at it. A longer arm makes a
*nonzero* verdict easier, so the box can pass where a shorter member is in
the band.

- A plate of 0.2 × 0.1 × 0.02 mm, placed in the world turned about `x` by
  `π − 3e-5`, and a 0.1 mm cube hung under it by its top against the
  plate's bottom (`fixture::rest`, orientation the identity), with slides
  `x` and `0` and a spin of zero.
- At `f64`, `x = 0` and `x = 10 µm` refuse `MateFault::Backwards`: the
  chord times an arm of a fraction of a millimetre is under `K·ε`.
  `x = 5 mm` and `x = 10 mm` place.
- At `Sym<Interval>` over `x ∈ [0, 10 mm]` the placement builds:
  `mate_chart_pole` reads `Positive`, with nothing undecided.
- The same at tilts `2.2e-5`, `1.5e-5` and `1e-5`. At `5e-5` every member
  places.

It takes parts well under a millimetre. At an arm of metres the
conditioning's own edge (`2·arm/R`) is far outside the pole's, and it
refuses the longer arm sooner, not the shorter one.

## What it does not reach today (measured)

The same document driven over its slide, `5 mm ± 5 mm`, `± 4.9 mm` and
`± 1 µm`, certifies nothing: one leaf, refused `Parted` at the placement.
The reason read for it is
`a-carried-frames-renormalization-is-logged-at-f64-and-not-run-at-the-box-scalar`,
so no certificate was found resting on this. Mending that row would
expose it.

## Owed

A nonzero verdict levered at an arm no longer than any member's, and a
zero one at an arm no shorter: a lower and an upper arm, or an arm in `T`
whose enclosure holds each member's. The second is what
`work/scalar/lever-arms-read-as-f64-bounds-still-enter-lever-t.md` asks of
this lever.

## Settled, 2026-12-25

The arm has two ends (`geom_core::ArmEnds`): `arm_of` reads each of its
terms, the copy's reach among them, at both. The pole is clear only where
the least arm shows it, opposed only where the longest does, and is
otherwise one undecided decision that a split may settle. The conditioning
is read over the same two ends: it refuses at the least arm, and clears at
the longest. The case above is a row,
`a_placements_pole_is_read_at_its_shortest_arm_interval.rs`: the box on
0 to 10 mm is open, and the box on 5 to 10 mm places.
