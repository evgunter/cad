---
id: half-angle-ladder-escalates-in-its-own-metric
kind: issue
title: The cone's half-angle ladder no longer answers but still escalates, in its tau metric, configurations the subdivision would certify
status: open
opened: 2026-10-02
priority: P2
cost: M
refs: [the-half-angle-ladder-certifies-in-band-configurations, 3805]
---


Found by REACH's ellipse lane, PR 3805's fix pass (2026-10-02).

## What

`circle_roots::half_angle_roots` answers by certified subdivision in
the residual's metres (`certified_subdivision`); the quartic ladder
before it no longer decides anything, but it still runs, and an in-band
sign it meets escalates as the door's decision (`ArcSphereRoots`,
`ArcCylinderRoots`, `ArcTorusRoots`). Its margins are read in its root
variable `τ`, which is arc length only to first order about the anchor
(along an ellipse, to within the semi-axes' ratio), so "in band" there
is not "in band" on the surface: it escalates configurations the
subdivision certifies.

## Measured

`conic_quadric::ellipse_rows::fuzz_rows`, the pinned seed (600 millimetre ellipses,
eccentricity to 25), at ε = 1e-6: 422 certified, 65 `Uncertain`, 113
escalated. With the ladder's `τ` scaled at the semi-major axis instead
of the semi-minor (a change that moves only the ladder): 500 certified,
92 `Uncertain`, 8 escalated — every one of the extra answers checked
against the true distance. At ε = 1e-9: 7 escalations against 0.

## The shape of a fix

Retire the ladder from the doors and give the subdivision the
escalation posture the first-harmonic door has: a piece called down to
the band (a double root) decides the residual at its midpoint, `Zero`
answering `Uncertain` and the band's gap escalating as the door's
decision. Rows that pin a ladder escalation by predicate name
(`conic_quadric::circle_wall_rows`' in-band rim row among them) move to the
subdivision's rows.

**Reached by a further row (2026-11-25, INSIDE's `inside-quartic-disc`
lane).** Once `depressed_quartic_roots` reads `Δ` exactly
(`geom_core::Real::quartic_sign_algebra`; it was read off the plain
formula, whose rounding of `Δ/L¹¹` here was 6.9e-6), `ellipse_rows`'
`a_graze_is_read_by_its_depth` row "wall r 500, depth 2e-8, tilt 0" escalates on
`conic_quadric_disc`: its ladder quartic's exact `Δ/L¹¹` is 3.89e-9, in
the band's gap in `τ`, while the crossing is 2e-8 m deep, past the band
in metres. The row now admits that escalation beside the slack's
refusal it expected (the roots there are unplaceable either way).


**Narrowed (2026-12-11, ONEROUND's `oneround/conic-distance-walk`).** The
ladder leaves the circle × torus door (`circle_torus::circle_walk`,
deleted by that unit; the walk is now `circle_torus::torus_method`'s) and
the sphere's and the wall's walk arm (`conic_quadric_method` off a cone):
both walk the conic's distance from the surface through the certified
subdivision alone (`geom_brep::conic_distance::walk`), so their
escalations no longer come from the ladder. The cone's ladder
(`conic_quadric::cone_ladder`) is what this row still covers; Ev's
answer on `[ev]` PR 9001 left the cone's doors charged, for a later
unit.

## Read 2026-12-26 (nothing run)

Which doors still reach the ladder: only the cone's. `half_angle_roots_past`
has one caller outside its own file in `geom-brep`, `cone_ladder`
(`curve_face/conic_quadric.rs`), on the `Formed::Ladder` arm for
`Surface::Cone`; every other surface on that arm goes to
`conic_distance::walk`. In `half_angle_roots_past` the ladder is one line,
`ladder_roots(f, &residual, &frame, rows, band)?`, whose answers are
dropped, before `certified_subdivision_past`. So retiring it is that line,
`ladder_roots`, and what only the ladder reads; what has to be built is the
band-gap escalation for a double root that the row describes.
