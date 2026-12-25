---
id: a-rims-nesting-unwraps-its-azimuth-over-stations-that-can-miss-the-axis
kind: issue
title: "`shell::chart_read` unwraps a run's azimuth over its stations, so a rim whose axis passes between the arc and a chord reads unwound"
status: open
opened: 2026-12-23
priority: P2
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

**A verb reaches it.** Found by the reviewer of PR 10180. The unit ball
from `ball_poled`, its pole tilted so that the axis pierces `z = b` at
`d` of that rim's radius, `2πk/6 + 0.0123` round; cut to `a ≤ z ≤ b`,
bored along `z` at radius 0.2, and opened through its sphere face at
thickness 0.01, ε 1e-9. The operand is `bored_zone` in
`crates/sweep/tests/shell_curved_mouth.rs`. At `a = 0.2`, `b = 0.6`,
`d = 0.99`, `k = 1` the zone opens to two bands.

**Some builds stand on the misread.** With the nesting read over 257
stations an edge in place of nine, 25 of the 42 bodies that build in the
reviewer's sweep of such poses refuse instead. So a finer reading alone
would lose bodies that are right: what the ordering answers for two rims
that both wind has to change with it. No wrong body was found in 751
poses.

## Done when

The nesting of a slit's two sides is read off the loops themselves and not
off stations, and the reviewer's poses that build today still build, each
meshed closed with the closed form's volume.
