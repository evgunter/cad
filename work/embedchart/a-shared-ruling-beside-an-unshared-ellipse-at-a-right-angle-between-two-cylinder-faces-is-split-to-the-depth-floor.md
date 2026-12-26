---
id: a-shared-ruling-beside-an-unshared-ellipse-at-a-right-angle-between-two-cylinder-faces-is-split-to-the-depth-floor
kind: issue
title: Two cylinder faces that share a ruling, each leaving its end along an unshared ellipse at a right angle, are refused at the ruling, and two section-end tests stop there
status: open
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

Two tests of `crates/sweep/tests/section_end_poses.rs` build on main and are
refused by the at-rest gate (2026-12-23, `embedgate/merge-main-2`
`4f42b28a51` with PR 9967's change, f64, default ε):

- `a_section_end_reads_the_same_wherever_the_part_sits`
- `a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_split_and_its_lever_builds`

(`..._refuses_as_the_inputs_at_the_boolean_and_its_lever_builds` passes there.)

Each stops at two places:

| side | pair | shared | refusal |
|---|---|---|---|
| Above | 4v1 / 7v1, two cylinder faces | the edge 3v1, a ruling | `Uncertified`, `Departure` |
| Below | 2v1 / 6v1, two plane faces | the vertex 1v1 alone | `Uncertified`, `Departure` |

**The edge.** The landing census logged the corner of the first test
(`probes/landing-census/raw/corners-deep.tsv` on
`origin/embedgate/landing-census`): on each cylinder face the shared ruling
meets an unshared ellipse at 90 degrees, one face `Local` at every depth
there. The pair is not stuck together: a trace at `stuck_together`'s refusal
logs nothing for it. Which reading declines the corner was not traced.

**The vertex.** Two planes sharing a vertex alone, one with a closed circle
there and one with a closed ellipse, both presented. That is the shape PR
10025 is about; this row is the edge's.

## What it is not

`a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart`
is a shared section spline beside another. Here the shared edge is a
coordinate line and the other a harmonic curve, which `reading_in` does have a
reading for (`Reading::Line`), so what declines it is something else.

## Read 2026-12-26 (nothing run)

- The shared ruling may be tens of nanometres long. Both tests
  (`crates/sweep/tests/section_end_poses.rs`) cut a unit cylinder by a plane
  through `(1, 0, d)`, `d` a few ε from the seam vertex, and the builds that
  are asked include `d` = ±`CLEARLY_OFF`·ε = ±50ε. The seam's stretch
  between the base rim and that plane is `d`, 5e-8 m at ε 1e-9. Which build
  refuses, and whether `3v1` is that stretch and not the other seam at
  `x` = −1, is not in this row: likely, not shown.
- If it is, the corner is not only an angle: a cell at the depth floor can
  hold both ends. `present_line_corner` (`crates/topo/src/injective.rs`) then
  goes through `corner_reach` to `far_corner`, which reads the far end as a
  second corner, and answers `Local` where the second is not read.
- `reading_in` gives a cylinder's line beside a harmonic curve
  `Reading::Line` with `Reflex::Unread`, so no run is tried after the line's
  own refusal, whichever exit it was.
- Next step: print the pose, the length of `3v1`, and which exit of
  `present_line_corner` or `corner_reach` answers.
