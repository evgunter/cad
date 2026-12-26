---
id: a-loop-on-a-spline-chart-has-no-carrier
kind: issue
title: A partner driven through the middle of a lofted wall refuses every boolean: the loop on the wall's chart has no carrier
status: closed
opened: 2026-12-23
priority: P0
cost: M
closed: 2026-12-24
---

## What

A rod driven across the middle of a lofted wall, so that it meets the wall
in a loop clear of the wall's four sides, refuses in all three operations:
`GermSectionUnbuilt`, its cause `Carry(Unminted(ChartLoop))`. Measured at ε
1e-6, 1e-9 and 1e-12 on two lofts, 18 runs of 18:

- three squares of half-width 1, 1.3, 1 at `z = 0, ½, 1`, with a rod of
  radius 0.2 along `x` at `y = 0.03`, `z = ½`;
- the unit square turned 0.15 a section, with the same rod.

The section was read whole and its closed branch certified; the listing
gave a `BranchEnd::Closed` no carrier
(`crates/geom-brep/src/pair_section/spline_implicit.rs`, `listed`), because
the chart lanes fitted a closed branch clamped, with a start, where C11
(`crates/geom-brep/README.md`) makes a closed loop's carrier periodic. The ℝ³
lane did that already (`ssi.rs`, `finish_r3`).

Behind it stood a second stop, `VolumeUncomputable`: the wall keeps the
partner's hole as a ring, which the spline volume lane did not read
(`work/quad/a-ringed-spline-face-has-no-volume-lane.md`), and the common
part's wall disc is bounded by two images, which it refused as fewer than
three.

A loop with no crossing on the pair at all, which the boundary pass cannot
start from an edge, is GERM's `interior-loop-cut-in` and not this row.

## Closed (2026-12-24, PR 10281)

The chart lanes fit a closed branch periodic, and the listing carries it on
its cells, its winding about the partner read over them. Rows:
`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`, and geom-brep's
`a_loop_on_the_wall_is_carried_on_a_periodic_carrier`.

A later operation reads the carried loop as any edge. A split of an edge on
a loop states each part's image on the part's own view of the loop
(`crates/topo/src/pcurves/site.rs`, `split_cache`); before, a part kept the
whole edge's, and a second split of the same edge refused it.
