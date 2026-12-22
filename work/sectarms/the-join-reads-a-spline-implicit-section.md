---
id: the-join-reads-a-spline-implicit-section
kind: unit
title: The join reads a NURBS x implicit section: open components carried, chart pads in metres, GermLane::PlaneWall retired for a NURBS wall
status: closed
opened: 2026-11-02
priority: P0
cost: H
refs: [point-containments-ray-test-has-no-spline-arm, a-two-edge-trim-loop-on-a-spline-face-has-no-volume-lane]
closed: 2026-12-14
branch: sectarms/join-retire-plane-wall
pr: 9283
---


Filed by the SECTARMS orchestrator (2026-11-02) from the NURBS arm's phase-0 plan. The arm's four stages build the classification and the whole reading on the knot rectangle. None of them makes the boolean's join read the result.

## What

Once `a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm` lands its whole reading (stage 3), the join still has to read a NURBS × implicit section through the value:
- carry open components with rim ends;
- convert the chart's pads to metres by the chart speeds (`pad_of`);
- match sites by foot along an open component;
- retire `GermLane::PlaneWall`/`WallPlane` for a NURBS wall (`topo/src/boolean/join.rs`).

This is what makes teapot wall 3 join once SPLICE clears its seam split. Tier: dual.

## Nodes

An arc that ends at a node is carried to it by
`a-spline-implicit-arc-is-carried-to-its-node`, the unit after this one
(split out 2026-11-12; the design is PR 6829's). This unit carries open
components between rim ends and leaves a node arc as stage 3b does.

## Done when

The join builds a sphere × lofted-wall union through the value, and the NURBS wall's plane-wall lane is gone.

**This now waits on INSIDE** (`blocked_on`): `work/inside/point-containments-ray-test-has-no-spline-arm.md`.
With stage B (PR 6879) the join completes for a sphere, cylinder or
torus across a lofted wall at the default ε and at 1e-6: its carried
chords certify at rest. The union still does not build, because the
next layer refuses: `BooleanError::Containment(PointInSolidError::KindUnsupported { kind: Nurbs })`,
`point_in_solid`'s ray test having no spline arm. That row is P3 on
INSIDE's slate while this unit is P0, so by the band rule
(`work/README.md`, "A blocker does inherit the band of what waits on
it") the part of it that lets a ray cross a lofted wall is P0 work; the
re-band or the split is the two orchestrators' to make. What is left
here once it lands is to pin the built union and its volume
(`sweep` `a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest`),
and the 1e-12 row, which stops at the chord's image
(`a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`).

## The ray test crosses the wall; the next stop is the result's edge-in-face check (2026-11-25, INSIDE `inside/ray-spline-face-arm`)

Point containment's ray test now reads a spline face (the line × spline
patch arm of `curve_face::cross`), so no run here stops at
`Containment(KindUnsupported { kind: Nurbs })`. Measured at the witness
ε (1e-9), `sweep` `a_partner_across_a_lofted_wall_is_joined_on_its_section_value`:

- a ball (r 0.25) across the flat wall, all five operations:
  `BooleanError::EdgeInFace { gap: CarrierUnread }`;
- the same ball across the flared wall: `EdgeInFace { gap: SplineFace }`;
- a brick across the flat wall: every operation builds, validates, and
  its volumes agree (∪ 9.09375, ∩ 0.03125, ∖ 8.96875 and 0.09375 against
  9 and 0.125);
- a brick inside the flat wall's face: `ResultInvalid { VolumeUncomputable
  { source: RingOnCurvedFace } }` (filed on QUAD,
  `a-ringed-spline-face-has-no-volume-lane`).

The row's rows now assert each run builds a valid body or stops past the
join and past containment; the edge-in-face stop is this unit's next
measured layer, not containment's.

## The result's edge-in-face check reads a carrier against a spline face and a spline against a plane it ends on (2026-12-11, `sectarms/join-spline-edge-in-face`)

Re-measured on main at `c87e3da6` before the change: at ε 1e-9 and
1e-6 the ball across the flat wall stopped at `EdgeInFace { gap:
CarrierUnread }` in all five operations, across the flared wall at
`EdgeInFace { gap: SplineFace }`; at 1e-12 every run stops at the chord's
certificate (`Escalated { check: PlaneNurbsHullValue }`).

The two gaps were one shape, `topo::boolean::slit::conic_or_line_on`
leaving a pair unread that the curve × face table reads:

- across the flat wall, the minted chord (a NURBS carrier on the wall
  and the ball) is asked against the floor's plane, on which both its
  ends lie: its net touches the plane, so the hull does not clear it,
  and the composite door, which reads it meeting the plane at its ends
  alone, was not asked of a plane;
- across the flared wall, the floor's circle arc on the ball, both ends
  on the wall, is asked against the wall: no carrier was read against a
  spline face. The table's spline-face arm
  (`geom_brep::NurbsLane::chart_meetings`) now reads it, off where every
  box is clear or holds one transverse meeting.

With both read, at ε 1e-9 and 1e-6 the unions in either order and the
prism less the ball build, validate, and measure within their brackets
of an independent quadrature of the ball's part inside the prism. The
common part and the ball less the prism build and stop at the result's
volume, a two-edge trim loop on the wall
(`work/quad/a-two-edge-trim-loop-on-a-spline-face-has-no-volume-lane.md`).
Pinned in `a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest`.

What is left here: the NURBS wall's `GermLane::PlaneWall`/`WallPlane`
(`topo/src/boolean/join.rs`), and the 1e-12 row, which stops at the
chord's image
(`a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`).

## Closed (2026-12-14, `sectarms/join-retire-plane-wall`)

Measured on main at `76f6484f` with an env-gated probe on the join's
lane dispatch (uncommitted), over `sweep`'s spline rows (the lofted
wall, lens, saddle, lofted cylinder, census, spline-spiric, degree-1
loft, loft body, sheath and mirror files) at ε 1e-9, 1e-6 and 1e-12:
no NURBS wall reaches `GermLane::PlaneWall`/`WallPlane`. `kind_arm`
arms a plane only against the analytic walls `meeting::PLANE_WALLS`
names, and a plane × spline pair inside a face of each operand rides
`GermLane::Carried` (since `sectarms/join-reads-spline-implicit`).
What still took the kind dispatch for a NURBS wall was a germ along a
*curved* edge of one solid inside the other's face:
`germ_branch` sent a curved edge to its own plane, and a plane × spline
pair has no plane lane on either side, so the join refused with
`CurvedBooleanUnsupported { kind: Nurbs }`. Eight segments, all in
`spline_subtract_intersect_census`: the lofted cylinder stacked on a
brick (both unions) and in a brick sharing its bottom or both caps
(O∪B, B∩O, B∖O); the census reads the witness ε, so the three rows
agree.

`germ_branch` now sends every edge germ of a plane × spline pair to its
foot's component, as it sends a straight one, so no NURBS × plane germ
reaches the kind dispatch. Those runs now stop where the loft prism's
flush runs already stopped: the section runs along a side of the
wall's rectangle and mints no carrier
(`GermSectionUnbuilt { why: Carry(Unminted(WallRegion)) }`), filed as
`a-spline-walls-rim-flush-on-a-plane-face-mints-no-carried-arc` and
pinned by
`a_lofted_cylinder_flush_on_a_brick_reads_its_rim_on_the_carried_section`.
No row yet runs that route past the mint: every input that reaches it
refuses at `WallRegion` (PR 9283's review probed a notched prism, a
frustum rim on the wall, a rod cap flush on the wall; each refused
earlier, at the crossing), so "rides its foot's component" has so far
only refused; it first builds when the item above lands.
The union across the lofted walls stays pinned by
`a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest`.
Its 1e-12 stop at the chord's image is
`a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`.

