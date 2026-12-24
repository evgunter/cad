---
id: a-blend-requests-size-is-decided-positive-and-handed-on-bare-so-three-mints-decide-it-again
kind: issue
title: A blend request's size is decided positive by predicate 1 and handed on as a bare Size, so three later mints decide the same number on the same band again
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Filed by BOXFINISH's spine-mint unit (`boxfinish/spine-mint`, PR 9140),
from the class its review named. `arms.rs` and `build.rs` are under
`crates/sweep/src/blend/`, BAND's ground. Not that PR's to fix: the
straight arm's re-ask predates it, and it removed one decision of the
same number (the post-battery mint's).

## Measured

Predicate 1 (`sweep::blend::build::request_size`) decides the request's
size positive on the run's band under `fillet3_size` (`Margin::of(size)`)
and hands on a bare `geom_core::Size`, not a witness of that decision.
Three later mints of the same number decide it positive again on the
same band:

- **Predicate 3's straight arm** (`sweep::blend::arms::regular_spine`):
  `geom::Radius::of_size(ball, RadiusMint::BlendCylinder.site(), band)`,
  the band cylinder's radius. The ball is the request's size, so the
  verdict is predicate 1's again, and its refusals
  (`Unregulated::Straight`, `Unregulated::Escalated` on a straight spine)
  are unreachable through the battery: only the bare door
  (`battery::spine_regularity`) and rows that build records by hand
  reach them.
- **A corner sphere's radius** (`sweep::blend::arms::ball_radius`):
  `Radius::of_size(radius, RadiusMint::Convention.site(), band)`, the same
  `Margin::of(r)`, refused as `SurgeryInvariant` with
  `BALL_PAST_THE_BAND`, whose own doc states it is predicate 1's premise.
- **A mixed corner's ring tube half** (`sweep::blend::arms::corner_ring`):
  `RingTorus::of_halves(tube, tube, RadiusMint::TorusTube.site(), band)`
  decides the tube `r` positive under `torus_tube_positive`, again the
  request's size (`RING_PAST_THE_BAND`).

Not a re-ask: `corner_ring`'s **ring half**, `(r + r) − r`, is a
different and, at `Interval`, wider decision than `r > 0` (the sum and
difference each round outward), so it decides something predicate 1 did
not.

Sibling across crates: `work/germ/a-swept-arcs-radius-is-decided-at-the-profile-and-again-at-its-walls-witness.md`,
a profile arc's radius decided at validation and held raw, re-minted at
`sweep::swept`'s `ARC_*_PAST_THE_BAND` sites.

## What closing it takes

Predicate 1 hands on a witness of its decision (a `geom::Radius`-shaped
"size decided positive on this band"), and the three mints above take
it instead of deciding again, so their refusals stop existing rather
than being unreachable. Logged decision counts per fillet then fall by
one per straight link, per corner sphere and per mixed corner's tube.

## A note for the fix (2026-12-13, the delta read of PR 9140)

On a straight spine, `BlendError::Escalated { decision: SpineRegularity,
source }` carries `source.predicate == "blend_cylinder_radius"`, so the
refusal's decision and its predicate disagree. Nothing keys on their
equality, and the battery cannot reach the case today, because predicate
1 decides first. Once the request's size is handed on decided, this
refusal is where the straight arm's decision has to be named
consistently.
