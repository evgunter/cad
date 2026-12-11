---
id: a-curved-cells-support-along-a-direction-loses-its-cancellation-off-the-axes
kind: unit
title: A curved cell's support along a direction is read with each partial enclosed in world coordinates before the dot, so the distance arm's bound depends on the body's pose
status: closed
opened: 2026-12-06
priority: P1
cost: M
refs: [a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth, a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone]
pr: 8643
branch: embed/framed-support
closed: 2026-12-10
---


## The defect

`clearance.rs`'s distance arm bounds the separation of two cells from below
by the gap between their supports along a direction `n`
(`support_separation`). For an analytic chart the support is the mean-value
form `⟨S(m), n⟩ + ⟨S_u(ξ), n⟩·(u − m_u) + ⟨S_v(ξ), n⟩·(v − m_v)`
(`Hull::Jet::support`), and it is read with `S_u` and `S_v` enclosed over
the cell as three intervals each in world coordinates, then dotted with
`n`. The scalar `⟨S_u, n⟩` is a combination of `cos u` and `sin u` whose
terms cancel; enclosed component by component they do not, unless the
frame happens to lie along the axes. So the bound depends on the body's
pose: loose by about `r·Δu²` on a posed cell, exact on the body as built.

## Evidence (measurement lane, probe `embed/notch-trace-probe` @`cad503b32f`, gate profile)

- The revolved notch turned or mirrored, plate `P` against the step's top
  `T` (no shared edge; `T`'s rim five bands over `P`): `Depth{40}` on main
  and on every tree in flight. 2,300 undecided distance readings along the
  whole rim, support gap −4.9e-6 to −7e-8 against the band. With the
  frame's legs dotted with `n` first (the probe's `framed_separation`,
  logged, never read) every one of the 4,826 undecided readings reads at
  least 5.000e-8, the true clearance.
- The same body mirrored, plate against flat cone (`S`,`P`):
  `Pairs{65536}` on main in 13.9 s; on mirror-image cells the support gap
  reads +2.92e-6 as built and −0.388 mirrored. The frame-local form clears
  65,438 of 65,458 undecided readings; the 20 it does not reach the shared
  arc.
- Rows: `a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth`
  (its `P`,`T` half) and
  `a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone`.

## What the unit makes true

A cell's support along a direction is the same enclosure, to rounding, in
every rigid pose of the body. Tier: single FULL review (a bound from below
every curved cell's distance reading rests on).

## Closed

By PR 8643. A cell's support along a direction is now read off its
carrier's cover over the cell (`geom::Surface::cover_over`, read through
`Cover::range_along` as `clearance`'s `Hull::Chart`), in the carrier's
frame. It is the same in every pose to rounding (the geom row
`a_rectangles_support_along_a_direction_is_the_same_in_every_pose`), and
the revolved notch certifies turned and mirrored. Residue is on this
slate:
`a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient`,
`the-mirrored-revolved-notch-at-interval-and-1e-12-is-refused-at-a-departure-between-its-flat-cone-and-a-step-wall`
and `a-carrier-over-a-chart-window-has-two-homes`.
