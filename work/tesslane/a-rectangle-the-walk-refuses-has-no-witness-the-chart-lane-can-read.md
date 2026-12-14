---
id: a-rectangle-the-walk-refuses-has-no-witness-the-chart-lane-can-read
kind: issue
title: A rectangle the curved walk refuses cannot be handed to the chart lane by any route, so whether that lane meshes it is unmeasured
status: closed
opened: 2026-11-16
closed: 2026-12-07
pr: 8613
---



## What

`tessellate::route_of` routes a ringless analytic curved face whose
stored images are iso forms by the curved lane's two doors
(`curved::iso_rectangle_shape`): a face both pass goes to the curved
lane's walk. Three walk refusals stand behind the doors, for faces they
pass that the walk still cannot take: `UnsupportedCurvedDomain` (the
zero-width slit, `curved::require_swept_rectangle`),
`MeridianFreeCurvedFace` (`walk::require_a_meridian`) and
`SingleColumnCurvedFace` (`walk::require_two_columns`). The chart lane
(`crate::trimmed`) reads the domain from the stored images and needs no
rectangle, so it might mesh such a face; the route never offers it one,
since both doors passed.

Whether it would is unmeasured. The witnesses are assembled through the
Euler doors (`mesh/tests/common/witness_bodies.rs`'s `slit`,
`one_circle_cut`; the single-column rows in `mesh/tests/errors.rs` and
`walk`'s units), and `topo::mint_pcurves` mints their images (it does on
the slit, the keyway, the lens, the half cap and the bow tie:
`witness_bodies::minted`). The slit with its images minted still
refuses `UnsupportedCurvedDomain`, because both doors pass it and the
route sends it to the walk. What is missing is a way to hand such a face
to the chart lane: a route override for a test, as
`tessellate::Routes::with` is for the curved lane's unit rows, or a
public one.

## What would settle it

Each walk refusal's witness, minted, handed to the trimmed lane by a
test-only route override, meshed at the reach probes' δ, with
`reach_probes::geometry` read on the result. If the chart lane meshes
them, the route could send a face the walk refuses there; that is a
routing change with its own measurement, not this row's.

2026-12-07 — (TESSLANE unit 6, PR 8613) both refusals it cites retired with the curved lane: `MeridianFreeCurvedFace` and `SingleColumnCurvedFace` (and `walk::require_a_meridian`, `walk::require_two_columns`) are gone, and those faces refuse at the lift's door (`DomainUnread { OuterOpen | Gap }`); the chart lane meshes every rectangle the walk read. Closing candidate.

## Closed (2026-12-07, PR 8613)

The question went with the lane that raised it. Unit 6
(`rectangle-faces-move-to-the-chart-lane`) retires the curved walk and
its three refusals, so every face this row could not hand to the chart
lane is handed to it by the one route, and the unit's per-face census
is the measurement the row asked for. What it read: each of these
witnesses is a body invalid at rest, and each refuses at the lift's
door, `DomainUnread { OuterOpen | Gap }`, where it refused
`MeridianFreeCurvedFace`, `SingleColumnCurvedFace` or
`UnsupportedCurvedDomain`; the slit witness's other face, which the
retired lane refused, meshes (9 triangles at δ), and its complement
refuses `TrimLoopOrientation`
(`iso_rectangle_door::a_zero_width_slit_passes_the_door_and_refuses_at_its_complement`).
No route override was built: none is needed with one lane.
