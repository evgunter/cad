---
id: a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray
kind: issue
title: a curved edge's definite sign at a corner is levered at its samples' chord from the vertex, which is no point's stand-off from the other direction's line
status: closed
opened: 2026-11-30
priority: P1
cost: H
branch: lever/corner-side
refs: [a-sign-between-two-directions-out-of-a-corner-names-no-claim-on-curved-edges]
closed: 2026-12-24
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

**At the dihedral wedge too (the first review of PR 7262, NOTE 2; added 2026-12-01).** A dome's equator reads `Crease` at margin 1.0 on main and on the turn lever's head alike: the lever from below is 2.0, the diameter, folded with the sphere's curvature arm 1, where no point of the face stands more than 0.7071 off the other's tangent plane. The reviewer could not build a band-flat curved pose (the revolve door merges an arc that lies within the band of its chord), so this is the over-lever shown at a definite margin, not a wrong verdict. The Zero's lever at these doors is measured from the edge's middle while its datum is read at each station (the second review's N4): the same row.

## Evidence from the delta read of PR 7942 (2026-12-04)

Reports: `analysis/oneround/sector-departure/delta-report.md` on
`oneround/sector-departure-review-r1` (`5efda405dc`) and on
`oneround/sector-departure-review-r2` (`b20d6a636d`), each with its probes.
Both reviewers, apart, built a pose where the unit's reach past a half turn
serves a first-order sign that the base leaves in band, and the sign is
false. Ruled this row's, and the unit lands with its lever: a chord
shortened to the base's number is no point's stand-off either.

- **On a body, through `Star::walk`** (the second report's
  `probe_e3_a_horn_at_an_arc_past_a_half_turn`): a square lamina less a
  circular segment whose arc, radius 1, arrives at P on the square's bottom
  side tangent to it but for a turn θ = ±k·ε (ε = 1e-9, K = 10). First k at
  which the star is served, unit / base: 185° 5.0 / 5.1; 200° 5.0 / 5.1;
  225° 5.0 / 5.5; 270° 5.1 / 5.9; 315° 5.0 / 5.2; a whole circle 5.2 / 5.2.
  The unit's lever is the reach, 2; the base's is shorter by up to 0.85 at
  270°. For θ < 0 the corner reads reflex, four bounds (a divider in each
  of the lamina's two faces), where the arc is below the line only for arc
  length under 2|θ|, by at most θ²/2, and the far point the lever is read
  at stands 2 off on the other side. Main serves the same false reflex from
  the base's k up; the unit adds the window between the two columns. The
  cut and the split walk that star at such a vertex; neither was run on it.
- **At the predicate** (the first report's two-circle pose): arc A on the
  unit circle through V and its diametral point, 270°; arc B on a circle
  whose centre is 5.5e-9 off, 162°. The unit reads `sin θ · 1.975 ≈ 1.09e-8`,
  definitely convex; the base reads `sin θ · 1.707 ≈ 9.4e-9`, in band, and
  refuses. Every point of A stands within 5.5e-9 of B's carrier, on both
  sides of it.
- The unit pins the horn body as a row at today's outcome, named false and
  pointing here; this row's unit turns it.

## The same strain in the link (2026-12-05)

Both designers weighing what the link's readers decide at raised it unprompted, and neither answer to that question settles it: a tilt `δ` between the tangents of two curved edges out of one vertex, levered at the edges' reach `l`, displaces the edges by `δ·l` only to first order; the bends add `Δκ·l²/2`, which can outweigh it at that arm. The link's second-order reading charges its first-order residue; its first-order reading charges no bend. So a definite first-order sign is the germ's and need not be the sign of the geometry at the scale it was decided at. It is the sector predicates' question as much as the link's. A probe one of them proposed, not run: two arcs leaving one vertex with tangents `1e-5` apart and relative curvature near `1/m`, reach near `1 m`, at ε `1e-9`; compare the decided sign with the edges' separation at the arm. The link's implementer (`oneround/link-departure`) was asked to send the body if it can show it, and not to fix it there.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
- 2026-12-23: parked on the design question itself, `a-sign-between-two-directions-out-of-a-corner-names-no-claim-on-curved-edges`, in place of the umbrella.

**Counts for which extent a corner's reading owes** (2026-12-22): how often a gathered cone's plane side, read at the probe's own extent, is not the side at the end of a shorter face is on `a-directions-side-of-a-faces-plane-is-levered-no-further-than-the-face-runs`.

## A second-order side is kept as a fact (2026-12-23)

Read, not run, by a designer weighing the question this row waits on: at
one shared vertex, `tied_vertex::read_tie` decides a parting's size by
`Margin::sagitta` and stores the side it turns to. For an ellipse of
semi-axes 10 and 1 against a circle 1e-8 off its curvature, the second
order gives the side that the edges themselves do not take (5.1e-13 one
way, then 8.9e-3 the other). The unit that builds the answer owes a body
for it.

## Specified (2026-12-23)

Ev approved the reading on PR 9905, decision 2. The specification is
`crates/geom-core/README.md`, "*Two edges out of one point*", and
`docs/DESIGN.md` `[topology.tiers]` item 3, both on `lever/ev-one-sided`.
The brief is `briefs/corner-side.md` on `lever/briefs`.

- 2026-12-23: the same false side at a vertex pair's cone, with its tables and rows, is dated on `the-bound-side-reading-takes-the-departure-record`.

## Closed (2026-12-24)

Every corner in `topo` and the lens in `sector_shape` read an edge against
the other edge itself: a known point past the band, the part before it on one
side. The two false rows named above now read as the edges stand:
`sector_shape::tests::a_lens_thinner_than_the_band_is_a_spike` and
`pinched_curves::a_tilt_between_two_curved_sides_is_a_valid_pinch`.

What is left, each on its own item: the tied vertex and `injective.rs`'s pairs
(`lever/corner-side-3`), `two-directions-near-a-tie-are-still-levered-at-curved-edges`,
`two-curved-edges-in-no-common-plane-have-no-side` and
`the-crossing-check-refuses-two-tangent-edges-whose-corner-reads-decided`.
