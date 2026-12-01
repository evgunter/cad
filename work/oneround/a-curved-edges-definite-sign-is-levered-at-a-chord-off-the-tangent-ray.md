---
id: a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray
kind: issue
title: a curved edge's definite sign at a corner is levered at its samples' chord from the vertex, which is no point's stand-off from the other direction's line
status: parked
opened: 2026-11-30
priority: P1
cost: H
blocked_on: [7948]
---


## The finding

From the second round of the fork on
`a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`, and
confirmed by the `sector-departure` lane (PR 7942) on 2026-11-30.

A sector's first-order signs are a sine or cosine between the TANGENT
directions out of the pivot, times a lever. For a curved edge the lever
from below is the greatest distance of the edge's samples from the pivot
(`geom_brep::edge_reach_bounds`, its sampled reach): a lower bound on the
edge's far distance from the vertex. A sample of an arc is not on the
tangent ray, so that chord times the sine is not a lower bound on any known
point's stand-off from the other direction's line. Two arcs that leave a
vertex at angle θ and bend toward each other with relative curvature κ stand
`sθ − κs²/2` apart, at most `θ²/2κ`, where the lever reads `sθ`. On a line
edge the product is exact. The departure record's bend enters only one
order down (the parting, where a first-order sign reads Zero along a
bound), not the first-order sign.

PR 7942 is no worse than main here on an arc under a half turn or an
ellipse, where the lever it replaces bounded the edge's diameter from below,
up to about 10% longer on the suites' ellipses. Past a half turn it is the
other way: the reach from below is LONGER than main's lever (main's over
the reach's bound from below measured 0.8 on the suites' arcs), so there
the head reads more definite signs than main, by a far point the tangents'
turn does not move.

Rows at today's outcomes, each false: `geom_brep::sector_shape` row
`a_lens_thinner_than_the_band_reads_definitely_convex` (two arcs whose
every point lies within the band of the other read a definitely convex
corner, on the merge base alike) and `topo::validate` row
`pinched_curves::a_tilt_between_two_curved_sides_reads_crossed` (a circle
leaving a pinch `1e-6` above another's tangent and bending below it read
crossed, on the merge base alike).

## What it waits on

PR 7948's text: a lever from below only "along an edge that runs straight
out of that point", and a definite sign otherwise a known point's own
stand-off. With Ev's yes this row is a unit: a curved edge's definite sign
at a corner read at a known point of the edge against the other direction's
line (or plane), counting every body whose outcome moves.

Also to settle in that unit, from a designer: a divider's lever from below
assumes the point at the corner's arm along the divider lies in the part
where both edges run; a face boundary that cuts into the sector before the
arm would break that.

## Evidence from the two reviews of PR 7942 (2026-12-01)

Reports: `analysis/oneround/sector-departure/review-report.md` on
`oneround/sector-departure-review-r1` (`b8b919cbf6`) and on
`oneround/sector-departure-review-r2` (`82c465b9ad`), each with its probes.

- **A first-order definite sign between two curved edges, false on a body,
  main and the unit alike.** A lamina whose loop passes one point twice: an
  arc of a circle of radius 2 bending down, and a second pass on a circle of
  radius 1, also bending down, leaving tilted 1e-6 above the first's tangent.
  The second stands inside the corner only for arc length under 4e-6, by at
  most 1.0e-12, and is 0.35 below it at x = 0.9; `validate` refuses
  `PinchCornerCrossed` on both. Also a lens of two arcs of radius 1000 over a
  chord of 1.265e-3, every point within 0.4e-9 of the other arc, read
  definitely convex on both. Past a half turn the unit's bound from below is
  longer than main's lever, so the sign is read more often there.
- **The second order is no stand-off either.** `corner_holds` reads, where the
  first-order side is Zero, the parting `(κ − κ_b)·û·l²/2` at the same arm.
  That is the separation of the two osculating circles at chord `l`, and the
  edges' only where both are circles: an ellipse of semi-axes 10 and 1 against
  a circle 1e-8 off its curvature at the pinch reads 1.25e-7 "inside", where
  the circle stands inside the corner by at most 5.1e-13 and the ellipse then
  rises 8.9e-3 clear of it. On main in the cut (`fate`); PR 7942 carried it to
  tier 3's pinch corners, the split's cone corners and the census's overlap
  corners, and its fix pass takes it back out of those.
- **The two orders are decided apart.** The jet `s·l + b·l²/2` is read as the
  first-order side at the arm and, only if that is Zero, the parting alone;
  the sum is never decided. On main in the cut.
- **Two corner predicates, two questions.** `validate::wedge_holds_named` (the
  base's: first order only, each side levered at the tested direction's own
  length) and `corner_holds` (the lesser of the pair, with the parting)
  decide differently on line edges too: a corner reaching 1e-3 against
  another pass's line reaching 1 at 5e-9 is crossed by the first (the line's
  far end, a point straight out of the corner, stands 5e-9 across the bound's
  line) and `Tied` by the second (a Zero over the part where both run, which
  its consumers then act on as "never part"). Which reading a pinch, a cone
  corner and an overlap corner are owed, over which extent, is part of this
  row's unit.
