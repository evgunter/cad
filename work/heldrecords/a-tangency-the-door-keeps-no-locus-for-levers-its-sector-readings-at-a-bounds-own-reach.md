---
id: a-tangency-the-door-keeps-no-locus-for-levers-its-sector-readings-at-a-bounds-own-reach
kind: issue
title: A glued tangency the door keeps no locus for still levers its sector readings at a bound's own reach (SecondArm::Unkept)
status: open
opened: 2026-12-18
---


Found by the FULL review of PR 9565 (`heldrecords/tangent-lump-shared-run`,
MINOR 1, 2026-12-18).

PR 9565 levers a glued tangency's sector readings at the two faces'
shared run off the locus the door kept (`GluedPairs::shared_run`, read
at rest by `boolean::tangent_extent`). Where the door kept no locus there
is no run to read, and `sectors::SecondArm::of(None)` answers
`SecondArm::Unkept`: `sectors::tangent_relative_side` reads each bound
at its own reach, the lever the row
`the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach` retired
elsewhere. `GluedPairs::beside` hands no touch there, so the first-order
bound readings read the bound's own departure, as before.

## The routes that keep no locus

- **A tangency along a rim both faces end on**, routed on the rim
  (`boolean::verify_distinct`, the `Some((rim, routing))` arm, which
  calls `route_rim` and records `curve: None`).
- **A handed tangency with no locus** (`verify_glued_contacts`, the
  `GivenDecision::Tangent { locus: None, .. }` arm): a fold step given
  the tangency without the curve it was decided along.

Making `Unkept` refuse (`TangencyUnsupported`, as an unread run does)
cost sweep
`a_body_on_a_rods_cap_glues_as_its_rim_reads::a_half_ball_on_a_flanged_rod_unions_to_its_closed_form`,
which went built→refused on an intermediate head of PR 9565.

## Owed

Read a run off the rim for the first route (the shared-run reader takes
a coaxial circle: `RunSite::Circle`), and decide what a handed tangency
with no locus levers at. Or show that neither route's sector readings
are a touch's second order. Not measured: no pose has been built where an
`Unkept` pair's bound reads a side its faces' common region leaves in
band.

## 2026-12-18 — the remedy, and a sibling

The designers' remedy, shared with
`a-touch-at-a-point-of-the-locus-levers-its-sector-readings-at-a-bounds-own-reach`
(faces that share no length of the locus, `SharedRun::NoLength`, read
down the same stand-in, `sectors::SecondArm::OwnReach`): a per-bound
arm, min(the own face's first exit along d, the other face's first exit
along d), never the bound's reach.
