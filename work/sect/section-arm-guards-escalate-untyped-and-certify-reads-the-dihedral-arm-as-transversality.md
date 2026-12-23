---
id: section-arm-guards-escalate-untyped-and-certify-reads-the-dihedral-arm-as-transversality
kind: issue
title: geom-brep: the section arms' other operand guards escalate untyped, and certify and must_carry drop the dihedral's arm rung
status: open
opened: 2026-09-30
---


(TOPO, the §5 second pass of PR 3513, on `geom-brep` ground: no single
owner, since `crates/geom-brep/src/intersect.rs` is germ's, reach's and
tang's, and `certify.rs` is unowned.)

## What

PR 3513 gave two raisers typed rungs:

- `SectionError::RadiusEscalated { radius: SectionRadius, diag }` for
  `cylinder_sphere_section`'s `cs_cylinder_radius`/`cs_sphere_radius`
  and `cone_cylinder_section`'s `coc_cylinder_radius`;
- `geom_brep::LeverEscalation`, whose `rung()` names a `LeverRung` beside
  its `diag()`, on
  `enters_material`, `enters_material_order2` and `classify_dihedral`.

The same class remains untyped elsewhere:

- The other section arms' operand guards still escalate as
  `SectionError::Escalated`, beside the pose trileans: the cone
  aperture guards (`coc_aperture_sin`, `coc_aperture_cos`, and
  `plane_cone_section`'s guard loop) and the plane × torus ring
  convention (`pt_tube_guard`, then `geom::ring_torus`), whose decision
  is `geom_brep::TorusConvention`. `route_pose` forwards them to
  `topo::replace_face`, which reads every escalation alike.
- `certify` reads both of `classify_dihedral`'s rungs as
  `CertCheck::Transversality` (`crates/geom-brep/src/certify.rs`, the
  `wedge_decided` match), so an in-band arm (a short edge, a tight
  radius of curvature) is told "the faces meet at too shallow an
  angle". `must_carry_over_edge`
  (`crates/geom-brep/src/dihedral.rs`) folds the rung into
  `MustCarryVerdict::InBand`, and the non-Boolean callers PR 3513
  touched mechanically drop it the same way:
  `topo::validate`'s rim screen, `topo::census`, `topo::splitting`'s
  rules, neighbourhood and finish, and `sweep::extrude` and
  `sweep::revolve::upgrade`.

## Repair shape

Give each guard its decision (`SectionRadius` for a radius,
`TorusConvention` for the ring convention, a new variant for the cone's
aperture), and have each door that wraps a `LeverEscalation` end the arm
rung in its length lever, as the Boolean's `BooleanDecision::LeverArm`
does.

## Since (PR 3513's fix pass)

`dihedral_arm`'s gate is `geom_core::k_stats::decide_positive_reported`
now: a decided-zero arm escalates with its decided margin rather than
`INVALID`. `certify`'s `Transversality` escalation reads that margin
(`wedge_decided` shares the gate), so a collapsed arm there quotes a
zero-band margin where it quoted an invalid one; it is still the arm's
question read as transversality, which is this row.

## Since (PR 3513's second fix pass)

`certify` and `topo::validate`'s rim screen now read the dihedral's arm
rung as its own decision: `CertCheck::TransversalityArm` and
`WedgeCheck::Arm`, both ending in `geom_brep::DIHEDRAL_ARM` (a length:
"move the geometry so that edge is clearly longer, and its faces curve
less tightly there", with the tolerance the arm gives), which the
Boolean's seam gate (`BooleanDecision::LeverArm(LeverArm::Seam)`)
shares. The fix pass had made both render a decided-zero arm as "if
this angle is intended, tighten the tolerance below …", valued from
the arm's length. Each reader's mapping has a row on a real
escalation: certify's on an intersection edge through a cone's apex
(`certify::tests::an_intersection_through_a_cone_apex_escalates_the_arm`),
the rim screen's through `WedgeCheck::of_rung`
(`validate::tests::a_dihedral_escalation_ends_as_the_rung_it_escalated_on`).
What remains of this row: the section arms' other
operand guards, and `must_carry_over_edge`, `topo::census`, the
splitting rules, neighbourhood and finish, and `sweep::extrude` and
`sweep::revolve::upgrade`, which still read only `diag()` and drop the rung
(none of them offers an angle tolerance: the split ends in its own
coincidence menu, and the others fold the escalation into a finding of
their own).


## Since (PR 3513's third fix pass)

One more reader drops the rung: `topo::rim_wedge::classify_shared_rim`
(`crates/topo/src/rim_wedge.rs`, its first-order screen's
`.map_err(|escalation| escalation.diag())`). Its only caller, the
declared-`Tangent` door's shared-rim route
(`boolean::verify_tangent_declaration`), reads any escalation there as
"the samples could not settle the rim" and ends in the bare class
refusal (`UnsupportedDeclarationClass`), so no refusal quotes the
dropped rung today; a caller that comes to end the escalation itself
owes it the arm's own decision.

## Since (FUSE, PR 3889)

`must_carry_over_edge` keeps the rung now (`MustCarryVerdict::InBand`
carries a `geom_brep::MustCarryEscalation`); what remains of it for the
sweep callers is recorded in
`work/encl/must-carry-in-band-verdict-does-not-say-which-decision-escalated.md`.

## Since (GERM, `germ/pt-degenerate-torus-ending`)

The plane × torus ring convention is typed now: both halves, in band
and decided, are `SectionError::DegenerateTorus(geom_brep::TorusRefusal)`,
and `topo::replace_face` carries it as `ReplaceFaceError::DegenerateTorus`.
What remains here is the cone aperture guards, and
`replace_face`'s two `route_pose` sites still fold
`SectionError::RadiusEscalated` into `ReplaceFaceError::Escalated`
(`crates/topo/src/replace_face.rs`, `neighbour_section` and the corner
plan), dropping its `SectionRadius`.

Moved from `work/issues/` to `work/sect/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

## 2026-12-01 — names this file cites that GERM S3a retired (PR 7998)

`coc_cylinder_radius`, `cs_cylinder_radius`, `cs_sphere_radius`, `SectionRadius`, `RadiusEscalated`: retired with the section arms' radius guards on a cylinder
and a sphere. Such a radius is decided once, where its surface is
minted (`geom::Radius`, under a row of `geom::rows::RadiusMint`), and
no section arm reads its sign. What this file says of those names is
the state before that; what it says of a torus's tube or ring stands.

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
