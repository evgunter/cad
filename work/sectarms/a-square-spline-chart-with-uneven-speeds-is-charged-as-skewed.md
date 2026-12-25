---
id: a-square-spline-chart-with-uneven-speeds-is-charged-as-skewed
kind: issue
title: A spline chart whose directions are square is charged as skewed wherever its speeds vary, which shortens its arms up to six times
status: open
opened: 2026-12-25
priority: P2
---

## Seen (the uneven sheet's trace, 2026-12-25)

`skew_discounted_arms` (`crates/topo/src/chart_region.rs`) bounds the skew by
the chart's least area over its greatest speeds, each taken at its own point.
On a flat sheet, square everywhere, with the control grid `x = -6, -4, 6` by
`y = -6, 3, 6` (degree 2 both ways), the discount is `3 − 2√2`: the arm along
`u` is 0.686, and the least speed is 4. It is sound, and loose in every
spline arm (`spline_chart_arms`).

**What it costs now.** A ring 20 ε off the outline on that sheet's slow side
(`u = 0.1`) refuses as not shown apart, its window's arm just short of what
the gap asks (by hand). The rings 100 ε off clear on their own windows, over
which the speeds hardly vary.

**What it does not cost.** Two lofts of squares, half-widths 2, 1, 0.5 at `z`
0, 1, 2 and 1, 0.8, 0.6 at `z` 0, 0.3, 3, at ε 1e-9. Each was split under its
top and over its bottom, had a pocket cut under its top rim and over its
bottom one, and had two pockets cut side by side, at 20, 50, 100, 1000 and
1e5 ε. With the sharper factor below, sampled and not proven, no answer of the
50 differs: 48 build, and a split 20 ε under the top refuses `SliverSector` on
both lofts either way. A ring near a closed wall's seam was not tried: the
boolean refuses there first.

## Owed

The greater of the discount as it is and `√(1 − c)`, with
`c = sup |S_u·S_v| / (inf_u·inf_v)`, where `c < 1`. It holds since
`|a·S_u + b·S_v|² ≥ (1 − c)·(a²|S_u|² + b²|S_v|²)`, and it is 1 on a square
chart. It takes one more reading in `geom_brep::chart_stretch_inf`, a bound on
the dot of the two derivative nets, and that function's doc states the
assembly.

- The sheet above: its arms are its least speeds.
- The ring 20 ε off on the slow side clears
  (`a_gap_is_in_the_band_only_where_both_its_bounds_are` holds it as refused).
