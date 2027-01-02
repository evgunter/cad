---
id: a-face-whose-loops-wind-round-its-wall-is-unread-by-the-chart-region
kind: issue
title: The chart region refuses a face whose loops run round its surface, though the region between them is there to read
status: open
opened: 2026-12-27
priority: P1
cost: M
design: true
---


Split from `a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region`, whose `SeamBranch` half is built (copies a period over, `seam_gate` and `across_copies` in `crates/topo/src/chart_region.rs`). This is its `LoopWinds` half.

## The refusal

`loop_uv_polygon` (`crates/topo/src/chart_region.rs`) reads a loop's lift first, and a loop that does not close in the chart (`Lift::closes_in_chart`) refuses `ChartRegionError::LoopWinds`. Such a loop is an open chain of chart points one period long, and a face bounded by it is the region between it and another winding loop (a band round a wall with no seam: `topo::test_support::seamless_drum`, `seamless_cone_band_on`), or between it and a pole (a cap of a sphere bounded by a latitude).

The rows that pin the refusal are in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`: `a_pair_on_a_stepped_wall_with_no_seam_refuses_by_its_loop`, `a_pair_on_a_stepped_cone_with_no_seam_refuses_by_its_loop`, `a_pair_on_a_wall_with_level_rims_refuses_by_its_loop` and `a_true_record_on_that_wall_is_unread_and_not_stale`. In SCALAR's tables (`work/scalar/a-pair-on-a-wall-with-no-seam-is-read-apart-by-the-polygon-of-an-open-loop.md`) this cost 16 right `PositiveArea` answers on the drum and 20 on the cone band.

## Why it is a choice

The copies reading now reads one face against the other's copies a period over, so any one period of a band, closed into a polygon, would be read right wherever the other face is drawn. What closes the band is the choice, and each answer has its own cost:

1. **Cut both chains at one chart coordinate `u₀`.** The polygon's hull is exactly a period, so the seam gate passes it as the full wall. The cut points are new vertices, each a point of a trim segment at `u₀`: a quotient on a straight image, placed at `f64` and enclosed at `Interval`, which nothing else in the door makes. The cut lines are not boundary: where the other face has an edge on one, the outlines read a touch (`TouchingBoundary`), so `u₀` would be chosen off the other face's vertices.
2. **Join the two chains' own first vertices, and the translate of that join a period over.** No new vertex: it is a fundamental domain of the band, whose copies tile it. Its hull is over a period wherever the two first vertices differ in `u`, and the seam gate refuses a face whose own outer is over a period (`SeamBranch`). That rule would be relaxed for a face drawn as a fundamental domain, and `copies_near`'s bound of four copies is argued from faces no wider than a period.
3. **Read the band as a band**, as the cylinder arm's full-wrap fast path does for a rectangle (`wrap_band`, `band_overlap`): the two chains as the band's lower and upper rims over the period, with no polygon. General trims need more than a rectangle's two levels.

A cap to a pole is a fourth shape: the chain closes against the pole's line `v = ±π/2`, which `certified_arms` refuses past (`ArmUnbounded`), so the cap needs the pole's own reading too.

Nothing was built on this half: the three readings differ in what they add to the door, and none is plainly right.
