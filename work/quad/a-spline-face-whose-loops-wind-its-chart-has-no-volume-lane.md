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
