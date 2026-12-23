---
id: a-rims-nesting-unwraps-its-azimuth-over-stations-that-can-miss-the-axis
kind: issue
title: "`shell::chart_read` unwraps a run's azimuth over its stations, so a rim whose axis passes between the arc and a chord reads unwound"
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found beside `winds-once-reads-a-whole-circle-as-an-octagon-and-misses-a-pole-between-the-two`,
whose reading of a turn no longer stands on stations.

`chart_read` (`crates/topo/src/shell.rs`), which `is_inner_of_concentric_pair`
orders two loops by, lays each run flat by stepping its azimuth from one
of an edge's nine stations to the next. Where the chart's axis passes
between the arc and the chord of two stations, that step goes the wrong
way round, and a rim that winds the period is laid flat as one that comes
back. `canonicalize_chart` asks this ordering of a slit's two sides before
it asks `sides_turn` whether the slit is a band's seam, so two such rims
could be read as a hole and its outer loop.

**No verb reaches it as far as measured.** It needs a chart that wraps
between two boundaries whose circles are tilted to its axis. The unit ball
between `z = ±½`, bored along `z`, is that shape. With its pole tilted to
pierce `z = ½` at 0.5 to 0.99 of the rim's radius, in 18 directions, the
offset door refuses each (`CarrierLaneUnsupported`) before the rim is read.

## Done when

The order is read off the loops themselves, or a row shows that no wrapping
pair reaches it.
