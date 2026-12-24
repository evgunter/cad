---
id: no-row-reads-the-reach-margins-rounding-terms
kind: issue
title: No row reads solid_contain::reach_margin's rounding_charge(terms): multiplied by zero it passes every topo row at two eps
status: closed
opened: 2026-12-12
closed: 2026-12-24
---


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

## Closed (2026-12-24, tracker clean-up): merged into `no-row-reads-the-reach-margins-tilt`

`no-row-reads-the-reach-margins-tilt` carries this row's sites and its fix.
