---
id: the-cone-poses-read-elsewhere-have-no-germ-frame
kind: issue
title: The cone poses the value reads elsewhere answer NoArm at the germ frame: a sphere on a cone's axis, a coaxial torus, two cones of one aperture on parallel axes
status: closed
opened: 2026-11-24
priority: P1
cost: M
refs: [cone-germ-pairs-against-a-curved-face-have-no-section-frame]
branch: sectcone/elsewhere-cone-poses
pr: 10139
closed: 2026-12-24
---


Filed by the join's cone-pair unit (`the-join-reads-the-cone-pairs-on-the-value`).

The swept cone poses ride the carried lane: the section table holds every
cone × cylinder, cone × cone and cone × sphere pair the value classifies,
and `topo` `join.rs` `rides_carried` carries them. Three cone poses the
value reads `ConeRead::Elsewhere` (`pair_section/cones.rs`) or reads on
their closed form (`KtStance::Coaxial`) are held by no table, so a germ on
them asks the frame, and `join.rs` `conic_section_frame_at` answers
`FrameError::NoArm`, which the Boolean refuses `GermFrameUnsupported`
(`join.rs` `frame_refusal`). The row
`join.rs` `a_cone_pair_read_elsewhere_refuses_its_frame_typed` pins the
first and the third.

- **A sphere on a cone's axis** (`ConeRuledPose::decide_sphere` reads
  `Elsewhere`): the section is circles about the common axis
  (`cone_sphere_section`). Every circle turns about the cone's axis, so
  the frame is that axis line, the loops sharing it, as plane × cone's
  axis-normal circles do (`pk_germ_frame`). A ball sunk into a
  countersink is this pose.
- **A torus coaxial with a cone** (`ConeTorusPose`, `KtStance::Coaxial`):
  likewise circles about the common axis (`cone_torus_section`).
- **Two cones of one aperture on parallel axes**: the difference of their
  forms `Q(p − k₁) − Q(p − k₂)`, `Q(w) = cos²α|w|² − (d·w)²`, is linear,
  so the section lies in the plane `n·p = c` with
  `n = cos²α·Δ − d(d·Δ)`, `Δ = k₁ − k₂` (never zero: `M = cos²α I − ddᵀ`
  is invertible and the common apex is read before). The section is that
  plane's conic on either cone, the shape `pk_germ_frame` reads, but the
  plane is computed: its margins need the rounding of `n` and `c` charged,
  and an open conic refuses `GermSectionOpenConic` as plane × cone's does.
  Two countersinks of one tool, overlapping, are this pose.

What a fix supplies: each pose's frame from its closed form, read where
the frame is (`conic_section_frame_at`), and the loop a germ takes decided
where it is minted (`germ_branch`) for the shared-axis circles. Witness:
a ball in a countersink under every op, and two overlapping countersinks.

**Added by SHELL's one-dispatch unit (`the-elsewhere-pairs-are-spelled-three-times`).**
`SectionRead::Elsewhere` now carries the door that reads the pose
(`geom_brep::ClosedDoor`: `ConeSphereCoaxial`, `ConeTorusCoaxial`,
`Unclassified` for the two cone poses, each with the side the cone stands
on), and `ConeRead::Elsewhere` carries it too. `join.rs`
`conic_section_frame_at` still learns that a pose is read elsewhere by
deciding the poses again itself (`ConeTorusPose::decide` and its
`KtStance::Coaxial`, `ConeRuledPose::decide_sphere`, `ConeRuledPose::decide`
over the frame's region), a second spelling of which poses are elsewhere.
A frame built here should dispatch on the door (`ClosedDoor::read`'s
`ClosedSection` names the circles about the common axis), not re-decide the
poses.

- 2026-12-18 (`sectcone/plane-cone-on-the-value`): `pk_germ_frame` is
  deleted; plane × cone rides the carried lane, its axis-normal circle a
  closed component of the value. The shared-axis frame this item names as
  its model now lives only in `PlaneConePose`'s components, not in a frame
  arm, so a fix here reads these poses on the value as plane × cone does.

- 2026-12-21 (SECTCONE U4, `sectcone/turn-lane-retires`): The frame lane's turn ordering is gone (`the-turn-lane-retires-and-conic-edge-germs-order-by-foot`): no pair has a curved frame (`join::pair_section_frame_at` proves straightness or refuses), so a frame for these poses has nothing to order their germs by. The remedy is the poses' components on the section value, ordered by foot parameter; until then they answer `NoArm` as before.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and a
  ball sunk into a countersink refuses.

- 2026-12-23 — In review as PR 10139 (`sectcone/elsewhere-cone-poses`). The three poses' components are listed on the section value through their door (`ClosedDoor::on_the_value`, `pair_section/door_value.rs`), and the join carries them; `join.rs` decides no pose. A ball sunk into a countersink and a torus coaxial with a cone build every op in either order. Two cones of one aperture on parallel axes list their plane's conic but still refuse at a seam's pierce (`CurvedPierceUnsupported`, as on main), so two overlapping countersinks do not build: filed `a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled` (P2) and `two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing` (P2), with `a-coaxial-ball-through-a-cones-apex-carries-neither-its-circle-nor-its-touch` (P3) for the apex touch.
