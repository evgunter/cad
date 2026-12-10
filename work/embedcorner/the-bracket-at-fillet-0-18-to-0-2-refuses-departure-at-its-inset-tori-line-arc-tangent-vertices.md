---
id: the-bracket-at-fillet-0-18-to-0-2-refuses-departure-at-its-inset-tori-line-arc-tangent-vertices
kind: issue
title: The bracket filleted at 0.18 to 0.2 refuses Departure at f64 on its top plane against an inset corner torus at the arc's line-tangent end vertices
status: open
opened: 2026-12-09
priority: P2
cost: M
refs: [three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced, a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation, a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving]
---


## Finding

From EMBEDSMOOTH lane `embedsmooth/bracket` (2026-12-09), tracing
`three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced`.
Main `2af09549c2`, release, default ε, `topo::clearance::embedded`
asked directly of the body
`band_mixed_corner_reach::the_bracket_builds_at_the_witness_sizes_and_up_to_its_real_limit`'s
fillet builds (the bored bracket, every edge), at depth 40 and 65,536
pairs (temporary probe, removed).

The bracket filleted at 0.18, 0.19 and 0.2 refuses at `f64`
`Uncertified { a: 1v1, b: 10v15, shared: Edge(39v1), arm: Departure }`:
4,396 / 4,125, 5,323 / 5,048 and 5,916 / 5,641. At 0.17 and at 0.21
through 0.248 it is `Embedded`. `1v1` is the plate's top plane
(`z = 0.5`). `10v15` is the torus that rounds the inset corner where the
boss's `(0.5, 3.5)` corner meets that plane (centre `(0.3, 3.3, 0.7)`,
ring `(0.4, 0.2)` at 0.2). `39v1` is its foot arc on the plane, radius
0.4 about `(0.3, 3.3)`.

At 0.2 the touching branch (`Bound::pair`'s `Outcome::Split`) splits
the pair with `Departure` on `39v1` at every depth from 8 to 40. The
last two cells are the plane's
`u ∈ (0.29980, 0.30117)`, `v ∈ (3.69980, 3.70156)` and
`u ∈ (0.69902, 0.70039)`, `v ∈ (3.29902, 3.30078)`, which hold the arc's
two end vertices `(0.3, 3.7)` and `(0.7, 3.3)`. There the arc runs on
tangent into the straight feet of the boss walls' bands. The torus's
cells are at its tube bottom `v ∈ (4.70625, 3π/2)` and at its span's
ends, `u ∈ (6.27705, 2π)` and `u ∈ (3π/2, 4.71546)`. This is the shape of
`a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation`
(PR 7320) and
`a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving`
(PR 8036), both closed. The witness row asks only 0.14, 0.149 and 0.249,
and it only builds them, so nothing pins this. Narrowing the sphere
faces' walk windows (the parent row's experiment) leaves it unchanged.
Not traced to the presentation clause. Only the as-built pose was
asked.

## What is needed

Traced to the clause of the plane's corner reading that returns at
those vertices, and a row that asks the door of the bracket at 0.2.
