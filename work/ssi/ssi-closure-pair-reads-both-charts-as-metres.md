---
id: ssi-closure-pair-reads-both-charts-as-metres
kind: issue
title: ssi: the march's closure pair reads the ℝ⁴ state, both charts, where its margins claim the carrier in metres
status: open
opened: 2026-10-03
priority: P3
cost: E
---

Found by the sweep of `ssi-step-rungs-mix-state-and-carrier-units`
(same class: a state-space quantity read as the carrier's metres).

## What

`march`'s closure pair (`crates/geom-brep/src/ssi/march.rs`, "the
closure pair", ~:1064) states its margins in metres but reads them off
the state:

- **The samples a closed trace keeps** (`MarchRead::ClosureSample`) are
  picked by the margin `h_meters − back`, with
  `back = distance_meters(next, seed)`. `distance_meters` (~:1219) sums
  `(Δxᵢ·scaleᵢ)²` over all four ℝ⁴ coordinates, so on the plane × NURBS
  lane it counts the plane chart's displacement and the wall chart's,
  each about the 3-D one: `back` reads about √2 times the carrier's
  distance to its seed, and each wall axis by its own chart speed rather
  than the metric.
- **`ssi_closure_tangent`** reads `cos φ = d₁·t₀` between unit ℝ⁴ state
  tangents, which hold the wall pcurve's direction too, not between the
  carrier's tangents.

- **The closure pop** (~:1091) drops the last marched state when it is
  "essentially the seed": the raw state distance `‖last − seed‖`, in
  mixed state units (parameter units on ℝ⁴, both charts), against
  `1e-12·max(h_meters, 1)`, a length in metres with a unitless floor.
  (Found by PR 3968's review.)

**The return itself is read in space since 2026-12-26** (`MarchRead::ClosureReturn`,
`ssi::march`'s `meeting`): on an oblique chart the scales read several
times the true distance, and a trace went round again
(`a-march-over-its-seed-goes-round-again`). What is left is which samples a
closed trace keeps, the tangent and the pop; nothing wrong has been measured
of those.

## Fix

(For `back` this was tried and is wrong: see the last section.)

Read `back`, and the pop's distance, as the carrier's
`(point(a) − point(b)).norm()` against a length in metres, and the angle
between the carrier's tangents (`carrier_jet`'s `C′`, the chart-A
velocity `tangent_speed` measures). On the ℝ³ lane the state is the
point and the scales are 1, so both are the same numbers there.

## Tried and taken out (PR 11476, 2026-12-26)

Reading `back` on the carrier alone, as **Fix** says, is wrong. An open
branch across a closed wall's seam ends at the point of space where it
began, one lap on in the chart. The last sample before the seam is then
within a step of the seed, the march reads `Closed` before it leaves the
rectangle, and `Ends::march_from` refuses `CrossingUnmatched`. Of 32
sections of closed tubes by planes, spheres and a sheet, the state's
reading answers 32 and that one answered 4.

- **A return needs the chart state to return as well as the carrier.**
  Metres on the carrier cannot tell a closure from a lap.
  `meeting` asks both: how far from the seed the trace crosses its plane, in
  space, and then whether that crossing is the seed's own place of the chart
  (`a_point_met_across_a_walls_seam_is_not_the_seed`).
- `a_plane_across_a_closed_walls_seam_is_one_lap` and
  `a_sheet_across_a_closed_walls_seam_is_one_lap` (`ssi/pair.rs`, slow set)
  hold it. The march alone is held in the fast set on each lane
  (`…_march_round_a_closed_wall_reaches_the_seam`).
- The angle between the carrier's tangents had no test of its own.
