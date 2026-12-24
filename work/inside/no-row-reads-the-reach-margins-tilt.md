---
id: no-row-reads-the-reach-margins-tilt
kind: issue
title: Three terms of the ray walk's margins (the reach's tilt, its rounding charge, a spline crossing's bracket) can be zeroed with every row green
status: open
opened: 2026-12-11
priority: P3
cost: E
---


Found by ONEROUND's U1 (`oneround/pads-deleted`, 2026-12-11), planting
the mutant for the term it kept beside a deleted pad.

`crates/topo/src/solid_contain.rs`, `reach_margin` (line 4071 at the
unit's base): the incidence the ray's rise is metered at is
`|d·n|/|n| + tilt`, `tilt` the carrier's residual at the root's point
over the least radius of curvature (`geom_brep::min_radius_of_curvature`),
which charges the root's point lying off the carrier. With `tilt`
multiplied by zero, all 5,001 rows of topo's `ci` profile pass. The
term is the only account of a root read off its carrier in
`reaches_root_in_band`, so a regression that drops it would land
unseen.

Owed: a row whose root's point stands off the carrier by more than the
band over the lever (a root solved on a stated carrier whose residual
at the solved point is not negligible, beside a met edge), where the
reach reads definite only with the tilt counted. Red against the tilt
dropped.

## Merged from `no-row-reads-the-reach-margins-rounding-terms`

Filed by ONEROUND's U1 (PR 9010's fix pass, 2026-12-12), from the
review of PR 9010 (its MINOR 3), beside
`no-row-reads-the-reach-margins-tilt`.

`crates/topo/src/solid_contain.rs`, `reach_margin`: the margin is
`rise − clearance + rounding_charge(terms)`, where `terms` sums the
advances, the root's distance off the passage's span, the points'
distances from the world origin and the curvature lever. With that
charge multiplied by zero, all 5,005 topo rows pass at two ε (the
review's mutant run on PR 9010's head). So nothing pins what the charge
does, and a regression that drops it would land unseen.

What it charges is the world-origin rounding of the two points at which
`geom_brep::implicit_residual` (a squared form over `2r` for the
quadrics and the torus) is read. U1 kept it as not a pad: deleting it
would leave that residual's own far-from-origin rounding uncharged. Its
re-posing is the residual's: reading the carrier about a point of it,
under `site-rounding-charges-owed-a-re-posing` ("Squared forms and
cancelling sums") and the far-centre row it names.

Owed: a row whose passage and root stand far from the origin (opposite
corners of the box, the least ε), where the reach reads definite only
with the charge counted. Red against it dropped.

## Merged from `the-ray-walks-spline-charge-is-pinned-by-no-row`

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at review (R1's
mutant M10 survives). This predates the PR: the old arm charged the
bracket the same way.

`solid_contain::spline_crossings` (`crates/topo/src/solid_contain.rs:3866`)
enters a spline face's crossing on the ray as its proposal's candidate.
Its charge is half its bracket, `(hi - lo) / 2`. The ray walk orders the
hits and decides each advance against the ray's start with that charge.

M10 sets the charge to zero, and every containment row still passes.
No row puts a spline face's crossing within its bracket of another hit
or of the ray's start, where the charge decides the order or the graze.

**What it needs:** a row where a spline face's crossing lies within its
bracket's half of another face's crossing, or of the ray's start. The
walk must then refuse or retry the ray, and not order the two by their
candidates.

## Banded (2026-12-24, tracker clean-up)

P3, cost E: three rows for three terms of the ray walk that a mutant can drop unseen. The code is right today. If ONEROUND removes the rounding charge first, that row falls away.
