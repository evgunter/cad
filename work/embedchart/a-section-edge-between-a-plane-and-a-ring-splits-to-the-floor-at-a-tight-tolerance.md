---
id: a-section-edge-between-a-plane-and-a-ring-splits-to-the-floor-at-a-tight-tolerance
kind: issue
title: At ε 1.37e-12 valid bodies whose section edges are fitted splines on a torus split to the depth floor or refuse at the first cells, though they are embedded at 1e-9
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P2
---

## Finding

From PR 10438 (2026-12-24), `f64`, depth 40, 65,536 pairs, asked whole with
`clearance::embedded`. These are `Embedded` at ε 1e-9 and refuse `Departure` at
1.37e-12, the least ε main runs. The number is splits.

| body | at 1e-9 | at 1.37e-12 | main at 1.37e-12 |
|---|---|---|---|
| drum ∪ a ring about its axis, across the slanted rim | 2,290 | 2,016, Edge `25v1` | 127 |
| that ring less the drum | 2,401 | 1,671, `26v1` | 79 |
| drum ∪ a tilted donut, in both orders | 1,743 | 937 and 846 | 938 and 847 |
| donut less a thin square bar / ∪ it | 533 / 513 | 935 / 696 | 41,793 / 1,666 |
| donut less a wider bar | 491 | 743 | 11,329 |
| donut less the half-round rod | 541 | 416 | 416 |
| donut less the bar rolled 20° / ∩ it | 629 / 263 | 9 / 0 | 9 / 0 |
| donut less a triangular bar, 20° / 60° / 130° | 514 / 506 / 525 | 2 / 0 / 0 | 2 / 0 / 0 |
| donut less the blunt triangular bar / that bar less it | 533 / 74 | 2 / 3 | 2 / 3 |

Main refuses every one there too, so nothing is lost at that ε. The others of
the set hold: the balls and the tilted rod across a rim, and two donuts joined.

**What it is not.** Tier 3 keeps the fact that the edge lies on the other face's
surface on every spline-edged row that was read there (200 of 200 at 1e-12, on
an earlier head; the drum's with the ring and with the donut at 1.37e-12), the
largest sum 0.214 ε. And it is not the gap at the vertex, which is read on the
chart: these counts did not move with that.

**Not traced.** Two kinds show: a pair refused in the first cells (the last three
lines), and a pair split to the floor. A fitted section has many more, shorter
knot spans at the tight ε, so a reading that walks a fixed number of pieces, or
evaluates the net at a parameter, may stop there first. That is a guess.

## Closed (2026-12-28)

Every body above is `Embedded` at ε 1.37e-12 on PR 10438 with main
`aff0984fb62`, in between 398 and 2,105 splits, and main alone still refuses
each. What changed between is main's: PR 11224 fits a section in far fewer
spans, among others. Which of them freed which body was not looked for.
`sweep::all a_corner_of_two_section_splines_is_embedded::a_drum_with_a_ring_about_its_axis_across_its_rim`
asserts every pair of its plane and ring faces `Embedded` at each tolerance.
