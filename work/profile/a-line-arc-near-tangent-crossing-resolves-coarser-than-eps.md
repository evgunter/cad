---
id: a-line-arc-near-tangent-crossing-resolves-coarser-than-eps
kind: issue
title: A line×arc crossing near tangency resolves coarser than ε at large radius
status: open
opened: 2026-11-09
priority: P3
cost: H
---


`crates/profile/src/seg.rs` `line_arc` places a secant line×arc pair's two crossings at `Line2::circle_heights`, the centre's height `∓ √(r² − h²)`, `h` the centre's side of the line. Near tangency the root is ill-conditioned: an error `δh` in `h` moves a crossing by about `r·δh/half`, `half` the half-chord. At radius 1.36e4 with a 2.7 m chord (`crates/profile/tests/tangent_arc_near_a_full_turn.rs`, `the_rows_three_radii_keep_their_end_vertex`), `h` carries a few ulps of `r` (≈3e-12 m), so the crossing is placed only to ≈3e-8 m, coarser than ε. The crossings then fall on the arc's end vertex inside the band and validation reads the loop as a `Touch`.

The PR 6594 review measured this against 50-digit truth. `Line2::side` gives an `h` error of +7.6e-13, and the half-chord moves by −7.7e-9. The unit perp-dot read the row used before gives −2.9e-12 and +2.9e-8. `√((r − |h|)(r + |h|))` fails the same way, so the cause is conditioning, not cancellation. The row passed on the coarser read only because its rounding happened to land outward. Its expectation now pins validation only where `r·(64·r·ULP)/half ≤ ε`.

Fix: read the crossing so that its error does not scale with `r/half`. For example, take it from the arc's own parameterisation near its end vertex, or certify it with the radicand's error charged. Either way, a clear loop at this scale validates instead of reading a touch.

## Two arcs do it too, at ordinary sizes (2026-12-23, SCALAR)

`arc_arc`'s proper secant places its crossings at `Circles2::crossings`,
whose half-chord is a root of the clearances, and it moves the same way.
Two arcs over one chord, 12 to 1000ε apart at the middle, are a real
loop whose circles cross at its corners. At ε = 1e-12 the crossings land
past Kε inside the arcs, and the loop refuses `NonSimple`, `Crossing`.

On main (`ab88b5d90`), arcs of bulge 0.2 over chords of 1 mm to 1 m,
1000 directions each: between 223 and 997 of each 1000 refuse, at every
gap tried. At ε = 1e-9, 1 of 28,000 does. Of 2,000,000 random lenses with
gaps to 31.6ε, 172,818 refuse this way at 1e-12, 417 at 1e-9 and none at
1e-6. It never accepts what it should refuse: it only turns real loops
away.

The two corners are vertices that both arcs share, so the crossings are
known there without the root.

A line and an arc do it at ordinary sizes too. The review of PR 10043
found that 309 of 12,000 triangles with one shallow arc side refuse at
`f64` as a `NonSimple` crossing and validate at `Interval`. The cause was
not traced; the shape is this row's.

## Up to the longest radius that a profile admits (2026-12-27, ONEROUND)

A profile's arc is refused past the radius that the run reads
(`seg::length_within_reach`: 1.0 km at the least ε, 731 km at 1e-9), so
this row's ground ends there. Inside it:

- **A lens of an arc and its own chord**, 10.5 to 11.9ε wide at 0.5 to 0.9 of
  the bound: four were drawn, and at each of ε 1.37e-12, 1e-9 and 1e-6 one
  at least was refused `NonSimple`, `Crossing` (the run stopped at the first).
  With the radius `f` of the bound, a distance off the circle rounds to about
  `0.08·f·ε`, and a crossing at an angle `θ/2` to that over the angle: a chord
  under about a fifth of the radius places its crossings coarser than ε.
- **Pairs of a loop that share a corner**, drawn hard (angles down to
  1e-7, radii to the bound), judged at 40 digits: of
  6,000 at each ε, about 800 clear ones were refused as a meeting at 1.37e-12,
  1,000 at 1e-9 and 1,560 at 1e-6.
- **No crossing deeper than 10ε was read clear**, in 400,000 pairs, nor in
  2.2 million certified crossings of 5.2 million pairs drawn by
  `profile::bound_radius_fuzz`.

**At everyday sizes, at ε = 1e-9, no clear pair is called a meeting.** 60,000
pairs that share a corner exactly, a line and an arc or two arcs, with radii
of 1 mm to 10 m, lines as long, and angles from 1e-6 up: 38,098 are clear by a
40-digit reading, and none was refused as a crossing, a touch, a tangency or an
overlap. 2,348 were refused undecided, each a corner within 0.25° of smooth at a
radius near 1 mm, and nearer yet at larger ones (0.01° at 10 m). The two curves
part there by a lobe about `r·θ²/2` deep, which is inside the band. The plainest
such pair is a line and a 1 mm arc whose corner is 0.23° off tangent. So the
wrong refusals are of long radii and of the least ε.

The corners at ordinary sizes that a person's rounded decimals leave undecided are
[`an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`](an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root.md)'s.
This row keeps the long radii and the least ε.
