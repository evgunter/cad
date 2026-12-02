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

PR 7942 is no worse than main here: the lever it replaces bounded the
edge's diameter from below, up to about 10% longer on the suites' ellipses.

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

**At the dihedral wedge too (the first review of PR 7262, NOTE 2; added 2026-12-01).** A dome's equator reads `Crease` at margin 1.0 on main and on the turn lever's head alike: the lever from below is 2.0, the diameter, folded with the sphere's curvature arm 1, where no point of the face stands more than 0.7071 off the other's tangent plane. The reviewer could not build a band-flat curved pose (the revolve door merges an arc that lies within the band of its chord), so this is the over-lever shown at a definite margin, not a wrong verdict. The Zero's lever at these doors is measured from the edge's middle while its datum is read at each station (the second review's N4): the same row.
