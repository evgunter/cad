---
id: curved-pierce-frontier-tells-one-story-for-several-decisions
kind: issue
title: topo: CurvedPierceUnsupported offers the declaration from every arm of curved_face_arm, including arms that read none, and the radius guards' decided arm renders as a join desync
status: closed
opened: 2026-09-30
closed: 2026-12-24
priority: P3
cost: M
---


(TOPO, the §5 second pass of PR 3513: the definite siblings of its new
decisions; premise corrected in the fix pass, the review's m-2.)

## What

`BooleanError::CurvedPierceUnsupported` (`crates/topo/src/boolean/mod.rs`)
is raised by `boolean::reduce::curved_face_arm`'s `frontier` closure
for every shape the crossing layer cannot take, and ends in "declare the
coincidence, or move the geometry" (`geom_core::DEFINITE_COINCIDENCE_RECOURSE`).

**At the arms with an endpoint on the carrier the offer is right.** The
review executed it (`probe_wall_roots_in_band_with_and_without_declaration`,
`curved_face_arm` against a unit cylinder wall): a line in the exactly
tangent plane `x = 1` with one end at the tangency refuses as
`CurvedPierceUnsupported` undeclared, and with its side face declared
`Tangent`, which the door verifies definite (`contact_pair_verdict`),
returns `Ok(Recorded)` through the declared-cover rung. A declaration
changes that verdict, so D4 ¶1 (i) offers it.

**The root lanes' in-band arms offer none for a different reason**, not
a fork: the declaration that would settle them is one the real door
refuses in band. At the same line moved an in-band distance off the
wall (`WallRoots(WallRung::Discriminant)` escalating), the door answers
a `Tangent` declaration of that plane `Escalated` (a gap of `5e-9`, in
band) or `Contradicted` (`1.1e-8`, past it), and `Rest` `Contradicted`
(`carrier_kind`); only a `DeclaredPairs` built past the door reached
`Ok(Recorded)`. So "move the parts so the edge clearly crosses the wall
or clearly misses it", with no declaration, is that decision's honest
in-band ending, and the definite frontier's declare offer at a
zero-endpoint arm is not its sibling story.

What remains is that the frontier offers the declaration from arms
whose verdict no declaration reads:

- `(Positive, Negative) | (Negative, Positive)` (a straddle): a root set
  that does not account for the straddle (`Constant`, `Miss`,
  `NoInterior`, `Unsettled`) refuses, and no `covered` arm exists for it;
- `(Positive, Positive)` against a cylinder or sphere: the belly arm's
  `Constant` and `Unsettled`, and against a torus the roots' `Constant`
  and `Unsettled`;
- `(Zero, Zero)` undeclared, whose roots came back other than
  `NoInterior | Elsewhere` (the `covered` twin reads the declaration,
  this arm does not);
- the circle rung's `Ok(Sign::Negative)` for a non-torus circle (an
  arc that crosses the wall), and an ellipse the rung has no arm for.
  (A spiric or NURBS edge no longer reaches this frontier: it refuses
  `CrossingCarrierUnsupported`, which offers no declaration —
  `reach/planar-crossing-lane-reads-a-curved-carrier-as-a-line`.) The rung's `Ok(Sign::Zero)` is not
  on this list: a declaration settles it (below).

A second definite sibling of the same shape: the declared-coaxial
cylinder × sphere arm's radius guards (`BooleanDecision::Radius`). Their
decided arm, `SectionError::DegenerateOperand`, reaches
`join::cs_pair_frame`'s catch-all and renders as `BooleanError::JoinDesync`
(2026-10-27: `cs_pair_frame` retired; the pose's decided arm now reaches
the join as `BooleanError::GermSectionUnbuilt`, `SectionUnbuilt::Refused`)
("A/B lockstep invariant violated … kernel bug"), while the in-band arm
names the radius lever. No in-tree caller passes
`CoaxialEvidence::Declared` yet, so neither arm is reachable from a
public door today.

## Repair shape

Carry on `CurvedPierceUnsupported` which arm refused (a closed type the
`frontier` closure's call sites set): an arm whose `covered` twin reads
the declaration keeps "declare the coincidence, or move the geometry";
an arm that reads none ends in its own lever (the root lanes' "clearly
crosses or clearly misses", the straddle's roots). A row per kind runs
the arm undeclared and declared through the real door, as
`reduce::declaration_order_rows` does. Route `cs_pair_frame`'s
`DegenerateOperand` to the radius decision's decided arm.

## Since (PR 3513's second fix pass)

The circle rung's two decided arms were executed through
`curved_face_arm`, a sheet of a cylinder against the canonical unit
wall, under each posture
(`reduce::declaration_order_rows::the_circle_rungs_zero_arm_takes_a_declaration_and_its_crossing_arm_takes_none`,
adopted from the review's `zz_coincfr_rows.rs`):

- **`Zero`** (a sheet of radius `1 + zero/2`): undeclared, both rims
  refuse at the frontier; declared `Rest`, which the door verifies,
  with the pair called one carrier, the carrier-identity rung reads
  the clearance zero and both rims are recorded. A declaration settles
  this arm, so the frontier's declare offer is true there.
- **`Negative`** (a sheet whose axis is offset by 0.3, its rims
  crossing the wall): the frontier under every posture. The door
  refuses `Rest` (`Contradicted`, `carrier_cyl_axis_offset`) and
  answers `Tangent` `NotCertifiable` (no witness supplied); a pair
  called one carrier past
  the door still refuses at the frontier, since the rung's covered
  arm reads only a zero clearance. No declaration settles it, so the
  offer is false there.
- An arc definitely one side of the wall (radius 0.9 or 1.1, coaxial)
  reads `Positive` and is eventless under every posture.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: the defect is which arm offers the declaration, and the radius guards sit behind CoaxialEvidence::Declared; the declare offer and the axis channel retire at stage 4. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Released by INTENT stage 4 E (`intent/s4-e-glue-on-zero`) (2026-10-09)

E makes both halves sharper.

- **The declare offer.** `CurvedPierceUnsupported` still ends in `COINCIDENCE_RECOURSE`, "declare the coincidence, or move the geometry" (`crates/topo/src/boolean/mod.rs:3415`–`:3422`). The glue door now declares every Zero-decided pair and every witness-verified tangency itself (`crates/topo/src/boolean/glue.rs:40`). The zero-endpoint arms whose `covered` twin read a declaration therefore get the cover undeclared, and a declaration settles no arm. The offer is false at every arm, not only at those the row lists. The offer's retirement is F's (`boolean-declared-doors-still-offer-the-declare-menu`).
- **The radius guards.** `CoaxialEvidence` is deleted, and `cs_pair_frame` decides the coaxial pose by its margin, so its arms are reachable from a public door now. `SectionError::DegenerateOperand` still falls into the catch-all `FrameError::Desync` (`crates/topo/src/boolean/join.rs:2696`), so the decided radius arm can render as a kernel-bug `JoinDesync` on a legal input. That half is live and needs no F.

## Re-homed at TOPO's cut (2026-10-11)

Moved from TOPO to TOPOTAIL when TOPO dropped to P2 and split on its priority seam (`work/topotail/log.md`). TOPO kept the Euler surgery doors; this row is a torn-record, refusal-recourse or code-hygiene row, or a parked boolean or placement row.

- 2026-11-02 — moved from TOPOTAIL to TOPO by `git mv` when TOPOTAIL merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TOPOTAIL had fallen far under it).

## 2026-12-01 — names this file cites that GERM S3a retired (PR 7998)

`BooleanDecision::Radius`: retired with the section arms' radius guards on a cylinder
and a sphere. Such a radius is decided once, where its surface is
minted (`geom::Radius`, under a row of `geom::rows::RadiusMint`), and
no section arm reads its sign. What this file says of those names is
the state before that; what it says of a torus's tube or ring stands.

## Closed (2026-12-24, tracker clean-up): fixed

Both halves are gone. No arm offers a declaration: the ending is `COINCIDENCE_RECOURSE`, which is "move the geometry" alone since stage 4 F. `FrameError` and `JoinDesync` are gone from the join, so no radius arm can render as a kernel bug.
