---
id: a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm
kind: issue
title: Two faces that end on one rim, leave it on one side and bend both ways round it overlap beside it, and no arm builds that overlap
status: open
opened: 2026-11-29
priority: P1
cost: H
---


Filed by the TANG lane on
`an-elbow-bent-back-into-its-pipe-meets-it-along-a-rim-and-a-crossing`
(2026-11-29), which landed the typed refusal this row's arm would
replace.

## Measured

The four poses of `crates/editor-core/tests/a_pipe_unions_with_its_elbow.rs`
that bend the elbow back into the pipe (a turn of +π/2 off either cap,
the pipe and the rod), pinned in
`an_elbow_bent_back_into_its_pipe_refuses_its_rims_as_an_unbuilt_overlap`.
Each wall pair (the pipe's cylinder, the elbow's torus) ends on the
cap's rim with the outward normals aligned all round (the routing reads
`RimRouting::Seam`) and both faces leaving it on the same side
(`rim_wedge::departures` reads `Departure::Same`): a nested touch. The
torus's curvature across the rim passes through zero at the two points
where the rim's radius points along the bend's axis, `(0, ±1, 2)`, so `κ_rel` reads
both signs round the rim, and the walls cross beside it. For the outer
pair the crossing is closed form: on the cylinder `x² + y² = 1` the torus
`(√((x−3)² + (z−2)²) − 3)² + y² = 1` reduces to `(z − 2)² = 0` (the
rim, doubly) or `(z − 2)² = 12x`, the branch `z = 2 − √(12x)` that
leaves the rim at its neutral points `(0, ±1, 2)` and runs down to the
pipe's far cap at `x = 1/3`.

Where it stops today, each stage bypassed locally (not committed) to see
the next:

1. **The glue door** (`boolean::verify_distinct`, step 3): the tangency
   table's second-order row (`contact_tangent_second_order`) rejects at
   the sample where `|κ_rel|` falls under its drift bound (margin
   −7.07, decided, not in band). With `contact_verify::bend_changes_sign`
   reading the stations both signs and `nested_rim` the touch nested,
   the door now refuses `BooleanError::RimOverlapArmUnbuilt`.
2. **The crossing layer, the pipe's edges**: with the door read as no
   tangency, the pipe's seam ruling, which ends on the rim with a double
   root against the torus, reaches `reduce::curved_face_arm`'s endpoint
   arm `(Zero, definite)`. No junction holds the end, so
   `junction_window` is `None` and `wall_crossing` over the whole span
   reads `SpanVerdict::Unsettled` (the double root at the end):
   `CurvedPierceUnsupported` on every pose. The junction's end window
   (`junction_end_window`) rests on the edge leaving the rim on the side
   the other face is not on, which a nested touch inverts.
3. **The crossing layer, the elbow's edges**: with (2) read as no
   interior root, the elbow's seam arcs ending on the rim tangent to the
   pipe's cylinder escalate `CurvedPierceEscalated` on
   `ArcCylinderRoots` (`conic_quadric_sub_side`, ±2.5e-9): the same
   double root at the end, from the other operand.

The section walk and the membership were never reached.

## What is owed

The overlap arm: a nested rim's touch glued as such, the end roots of
both operands' edges on it factored without a junction (the end window
on the nested side), the section's branches that leave the rim at the
bend's neutral points traced from those tangent points, and the
membership of the overlap they bound. The union's true answer for the
pinned poses is the pipe's volume plus the elbow's less their shared
region, which has no closed form: a fixture computes it independently
(quadrature over the pipe's section of the elbow's angular extent).

## Measured again, 2026-12-26

- **The section's branch has a name.** With the cylinder's own equation
  added, the cofactor `(z − 2)² = 12x` is a sphere about the far side of
  the torus's core, so the branch is a cylinder × sphere section in one
  loop that crosses at a clear angle through both neutral points. The proof
  and the class are in `crates/geom-brep/src/pair_section/shared_meridian.rs`.
- **The elbow slid out of the pipe's mouth** (its rim 0.3 past the cap, the
  same radius and direction) refused every operation in both orders as
  `GermSectionUnbuilt` (a tangent section): no rim is shared there, and what
  was missing was only that the section value listed the branch. It lists it
  now, and the pose builds
  (`crates/sweep/tests/an_elbow_slid_off_a_rods_mouth_cuts_along_its_branch.rs`).
- **The elbow slid into the pipe instead** (its rim 0.3 below the cap, on the
  pipe's wall) refuses `CurvedPierceUnsupported` or `CurvedPierceEscalated` by
  the order: stages 2 and 3 above, with no shared rim. Its neutral points lie
  inside the pipe's wall, where the node pass would refuse them next
  (`NodeWhy::Neutral`).
- **A nested rim whose bend keeps one sign refuses too, on another arm.** A
  half-ball in the rod's mouth (radius 1, its rim the rod's) refuses
  `CurvedPierceEscalated` in every operation and order, and a body whose wall
  is a torus fatter than the rod below the rim refuses
  `CurvedPierceUnsupported` or `CurvedPierceEscalated` by the order. The
  door reads both as no tangency, and the crossing layer then meets the
  double root that stages 2 and 3 above describe.

So what is left is the crossing layer's end roots on a nested rim, the touch
glued along it, the neutral points minted as nodes, and the membership.

- 2026-12-23 — P1, from P2: measured poses refuse, and
  `crates/topo/README.md` C7 states the gap beside its rule.
