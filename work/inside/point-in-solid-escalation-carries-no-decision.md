---
id: point-in-solid-escalation-carries-no-decision
kind: issue
title: topo: PointInSolidError::Escalated carries no decision, and its refusals end in the coincidence menu with no declaration door
status: open
opened: 2026-09-29
priority: P2
cost: H
---


(CONTACT-10 implementer, from the §5 sweep of `contact/10-contain-endings`;
narrowed at its merge with `main` against what PR 3493 did.) The rule is
D4 ¶1 (i) in `docs/DESIGN.md`: the recourse follows from the decision
and its verdict, and the decision is a closed type at its site.

## What CONTACT-10 left here

CONTACT-10 carries the planar loop walk's decision (`LoopDecision`) and
contfp's own (`boolean::ContainDecision`) to every renderer:
- `validate::classify_contain` at rest;
- the census's `Undecided::WitnessTooClose(Some(_))`;
- the Boolean's `BooleanDecision::Containment { decision, escalation }`.

**What it does not carry is the point-in-solid door's own escalation.**
`PointInSolidError::Escalated { face, diag }`
(`crates/topo/src/solid_contain.rs`) is raised from some thirty
rows of that door: its chart trims, wall outlines, ray × surface roots
and point-in-window tests. It names none of them, and it does not say
how its reading stands (an in-band margin, a straddle of two bounds, or
a row decided and still refused).

Every chain spells "no decision named" one way: `decision: None`. Those
chains are:
- `contain::solid_err` (and `sphere_region`'s `RegionRefusal::Escalated`);
- `Undecided::WitnessTooClose(None)`;
- `classify_point_in_solid`;
- `BooleanDecision::CONTAINMENT_UNNAMED`.

Every door ends these in the one unnamed lever,
`boolean::placement_lever(None)`: "move the geometry so the point lies
clearly inside or clearly outside the face". At the Boolean that lever
is under `LeverPass::ByRung`.

`impl Display for PointInSolidError` still ends `Escalated`,
`RayExhausted` and `Loop(RayExhausted)` in `COINCIDENCE_RECOURSE`
("declare the coincidence, or move the geometry").
The point-in-solid door takes no declaration a face pair could name (a
ray cast's graze, or a point near a face of the other solid, is not a
pair of faces), so the menu's first arm is advice nobody can follow
there. The Boolean shows these through
`BooleanError::Containment`. That is the refusal PR 3513's executed
offers meet later, the stories `topo::test_support::LATER_STORIES_OWNED`
logs under this row (moved here from
`contain-escalation-carries-no-decision`, whose notes record the poses).

## Repair shape

Give the door its own closed decision type on `Escalated`, the way
`LoopDecision` and `ContainDecision` name the walk's and contfp's, and
tag each site's reading with `splitting::Escalation`. Three things
follow from 3493's finding:
- each rung's pass set is the caller's;
- the torus trim's ring convention is `geom_brep::TorusConvention`, not a containment rung (PR 3506);
- a ray-cast rung is no size the user chose.

Then end the `Display` arms through the decision.

## Note (GERM `[sizes]` S7, PR 8230, 2026-12-05)

`TorusConvention` (`geom_brep::torus_convention`, re-exported from
`topo`), cited above, is deleted. Its two halves are now decided where a
torus is minted: the ring half `R − r` under `ring_torus_convention`
(`geom::RING_ROW`) by `geom::RingTorus::of`, whichever producer mints,
and the tube half as a radius under its producer's row
(`geom::RadiusMint`). A repair above that ends in
`TorusConvention::{Tube, Ring}` ends in those mints' refusals
(`geom::NotARingTorus`, the radius mint's) instead; the question this
row asks is unchanged.

## Read 2026-12-26 (nothing run)

- Is `decision: None` still minted? Yes: `contain::solid_err`
  (`crates/topo/src/contain.rs`) for every `PointInSolidError::Escalated`, and
  one arm of `crates/topo/src/spline_region.rs`. The census still reads it as
  `Undecided::WitnessTooClose(None)`.
- A region's escalation reaches that door through one conversion in
  `crates/topo/src/region.rs`: `RegionRefusal::Escalated(diag)` to
  `PointInSolidError::Escalated { face, diag }`. The sphere and torus regions
  share the refusal type, so a decision has to be put on it first, or it is
  lost before the door's own type sees it.
