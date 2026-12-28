---
id: a-spline-face-whose-loops-wind-its-chart-has-no-volume-lane
kind: issue
title: A spline face whose loops wind its closed chart has no volume lane, so a seamless spline tube refuses VolumeUncomputable
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Split from `a-ringed-spline-face-has-no-volume-lane` when the trimmed lane
took rings, on 2026-12-23.

A seamless spline tube built through the public Euler doors (a net closed in
`u` between a floor rim and a roof rim, each once round it;
`crates/topo/tests/a_seamless_spline_tube_reads_its_sense.rs`) passes tiers 1
and 2 and refuses tier 3 only at check 7, `VolumeUncomputable` on its wall.
Each rim winds the closed channel, so on the chart it is a line from one
side to the other and closes only through the seam. The trimmed lane
(`crates/geom-brep/src/props/quad/trimmed.rs`) takes Green's sum over loops
that close on the chart, and refuses this one by name. A lane for this class
joins the two rims along a seam, whose two passes cancel. The row above pins
the refusal as the only finding on the honest tube, so it goes red when the
lane lands. No boolean, loft or sweep door leaves such a face today.

## A design: the band slit into one closed walk (LATHE, 2026-12-24)

Written by LATHE's lane as code against PR 10291's head, and left here
undelivered: no body LATHE builds needs it. It was never compiled or run,
so each point is a design and not a measurement.

- **One walk.** The first rim, a straight chord from its end to the second
  rim's start, the second rim, and a chord back to where the walk began.
  The two chords are one curve of the chart a period apart, walked opposite
  ways. In the cover the walk winds some points by an integer other than 0
  or 1 where a chord runs over a wavy rim, but summed over the copies a
  period apart it winds each point of the band once. The integrand repeats
  a period on, so Green's sum over the walk is the band's own flux and
  area, whichever curve the slit is. The same holds for a chart closed in
  `v`: nothing needs the chart transposed.
- **Reach.** `quad::trim_in_cover` already repeats the net over every lap
  that a chord touches, so the walk goes through it like any other.
- **The end of a rim that winds** is its start moved by the periods it
  winds (`Lift::winding`). `quad_lane::loop_chords` closes a walk on its own
  start, and needs that shift where it hulls the last vertex with the first.
- **The slit is charged the seam's gap.** No edge lies on it, so no row's
  envelope pays for how far the chart's two boundary rows stand apart. That
  is `chart_cover::laps::Laps::gap`, as each crossing chord's `env`.
- **The density reading must not be asked.** `trimmed`'s
  `AreaRule::by_density` brackets each band of the area by the region's
  chart area times the density's range, which holds only for a region
  covered once. A slit walk need not cover it once, so the area takes the
  cell rule alone.
- **What has to be shown first**, beside `loops_bound_a_region`: the loops
  are exactly two; they wind one channel opposite ways, on a chart open
  across it (`spline_trim::strip_channel`, check 6's rule); their strip form
  decides a side (`loops_side` with that channel); and they are apart,
  `LoopsApart` asked of one rim against every copy of the other a period on
  that it runs beside. A tube with a hole in its wall as well has three
  loops, and stays refused.
- **One loop that winds alone** (a cap round a collapsed row, with no seam)
  reaches the lane through `trim_lifts`' one-loop arm, which does not ask
  whether the loop closes in its chart. It should refuse there by name.
