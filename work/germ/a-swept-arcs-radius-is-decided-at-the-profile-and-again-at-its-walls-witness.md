---
id: a-swept-arcs-radius-is-decided-at-the-profile-and-again-at-its-walls-witness
kind: issue
title: A validated profile arc holds its radius raw past its arc_radius gate, so the sweeps decide it again at each wall's witness and each circle, where a refusal can only be an invariant or a panic
status: open
opened: 2026-12-01
priority: P3
cost: M
---


Filed by GERM's S3a lane (`germ/sizes-s3a`).

## Measured

S3a (the `[sizes]` build spec (`docs/GERM-SIZES-BUILD-SPEC.md`, deleted when its last stage merged; read it at `358240c112`) §S3a) mints a cylinder's and a
sphere's radius witness (`geom::Radius`) where the surface comes to
exist. Two sweep producers mint it from a profile arc's radius:

- `sweep::extrude`'s `side_surface`, the arc's cylinder wall
  (`geom::Radius::new(arc.radius, ctx.band)`,
  `ExtrudeError::WallInvariant`);
- `sweep::revolve`'s `classify_segment`, the sphere an arc centred on
  the axis sweeps (`RevolveError::WallInvariant`).

The profile's validation has already decided that radius positive on
the same band: `profile`'s gate `ArcRadius` (`arc_radius`) escalates an
arc whose radius lies in the band. A three-quarter arc of radius
`0.9·K·ε` and its closing chord, which pass the sliver gates on their
sagitta and chord, refuse there
(`Escalated { gate: ArcRadius, predicate: Some("arc_radius") }`), and a
half-disc of radius `9ε` refuses at `segment_straightness` before it.
So the sweep's mint is a second decision of the profile's fact, in the
decision trail of every extruded arc and revolved sphere, and
the mint's refusal is reached by no profile validated at the run's
tolerance. S3a's fix pass types it as what that makes it, a kernel
invariant (`WallInvariant`, its detail `sweep`'s `swept::ARC_RADIUS_PAST_THE_BAND`),
with no row but its rendering's (`editor-core`'s
`refusal_concision_chains`, where it is admitted as stating no recourse
under this file). A mutant that mints either wall on `Band::least()`
stays green for the same reason: the two bands differ only on radii the
profile's gate has already refused.

A revolved cylinder is not in this class: its radius is its vertex's
radial coordinate, decided once under `axis_vertex_radius`, and that
decision is the witness's mint
(`sweep`'s `a_revolved_cylinders_radius_is_decided_once_at_its_vertex`).

## What a fix has to supply

One decision per arc: the validated profile's arc carrying the radius
its `arc_radius` gate decided, as a witness the sweep reads, so the
wall's mint decides nothing and `WallInvariant` goes. `[sizes]`' conic
stage (S5) changes what an `Arc2` stores, and is where this lands.

## S3b: the revolved torus joins the class

S3b (`germ/sizes-s3b`) mints the torus's ring witness
(`geom::RingTorus`) at the same site: `sweep::revolve`'s
`classify_segment` reads an arc clear of the axis as a torus wall after
deciding its reach `R − r` (`ClearanceDecision::ArcReach`) on the run's
band, then mints the ring with `geom::RingTorus::new(rc, radius, band)`,
which decides the tube `r` (`torus_tube_positive`) and the ring half
`R − r` (`ring_torus_convention`) again. The tube is the profile's
`arc_radius` fact, the ring half the classifier's reach, so the mint's
refusal is reached by no validated profile: it is typed
`RevolveError::WallInvariant` (`swept::ARC_RING_PAST_THE_BAND`), and a
mutant moving its band is equivalent for the same reason
(`sweep`'s `a_revolved_torus_holds_the_ring_its_wall_decided`). The
fix above (the arc carrying its decided radius) lets the wall mint the
ring with `RingTorus::of_sizes` and decide only what is new.

## Merged from `a-validated-arcs-radius-is-held-raw-past-its-gate`

The same raw radius (`geom_core::Arc2`, held by `profile::SegmentKind::Arc`) is minted a third time where a sweep circles the arc. `sweep::swept::validated_arc_radius`, read by the infallible `placed_segment_spec`, mints a `Size` it can only panic on (`ARC_RADIUS_PAST_THE_BAND`). The validated arc holding the `Size` its gate decided retires that panic together with the two `WallInvariant` mints above. The profile crate owns the type.

## An ellipse arc's semi-axes join the class

The two semi-axes are decided past the band at the profile's semi-axis gate and again where an arc's radius is: at the spheroid's witness (`geom::SpheroidRadii::new`, in `sweep::revolve`'s `spheroid`, a refusal typed `RevolveError::WallInvariant`), and the edge's sizes (`sweep::swept::validated_semi_axis`, which can only panic on `ELLIPSE_RADII_PAST_THE_BAND`). The same fix retires them: the validated arc holding the sizes that its gate decided.
