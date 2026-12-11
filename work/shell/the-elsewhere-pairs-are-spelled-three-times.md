---
id: the-elsewhere-pairs-are-spelled-three-times
kind: issue
title: The pairs the section value reads elsewhere are dispatched by three kind lists, one per reader
status: closed
opened: 2026-12-06
priority: P1
closed: 2026-12-06
pr: 8611
---


Two implementations of one logic, found in the review of the `section_closed` restructure (PR 8527). D3 "One reading per question" (`docs/DESIGN.md`) says a reader that asks at kind level goes through the reading's own kind-level description: kinds to arm, then that arm's method. For the pairs the section value does not build, no such description has a method in it.

## Evidence

`geom_brep::pair_section` answers `SectionRead::Elsewhere(PairRoute)` for:
- plane×plane and plane×cone;
- cone×Nurbs/Approx and every spindle pair;
- the coaxial cone×sphere and cone×torus poses, two cones it does not classify, and the closed plane×torus pose (`HeldRead::ClosedPlaneTorus`).

`PairRoute { rung, implemented, note }` carries no method, so every reader that must act on an `Elsewhere` re-derives the closed-form door from the kinds, each its own way:

1. `geom_brep::intersect::route_pose`: one arm per kind pair, calling `plane_plane_section`, `plane_cone_section`, `cone_cylinder_section`, `cone_sphere_section` (inside the cone arm's `Elsewhere`), or `PlaneTorusPose::decide`.
2. `geom_brep::pair_section::arm`: the `Arm::Elsewhere` list, and the `ConeRead::Elsewhere` and `KtStance::Coaxial` returns inside its cone arms.
3. `topo::offset_derive::closed_candidates`: its trailing `match (new, held)` over plane×plane, plane×cone and cone×{cylinder, sphere, torus}, plus two bypasses ahead of the value (plane×cylinder over the edge's region, cone×cylinder through `cone_cylinder_section`, because the value builds every pose of that pair).

`step-import`'s `served_pair` is now handed an `elsewhere` closure for the same case.

The three can disagree. Two such disagreements were found and fixed in PR 8527:
- two cones through one apex were served by (1) and refused by (3) with a prose note;
- cone×cylinder is built by (2) and read on its coaxial closed form by (1) and (3).

## Shape proposed

The section reading owns one total kind-pair dispatch whose arms carry their method, not only a note. For example, `SectionRead::Elsewhere` holds a `ClosedDoor` enum, one variant per closed-form door (`PlanePlane`, `PlaneCone`, `ConeCoaxial`, `PlaneTorusClosed`, …) plus `Unclassified`, with a single `ClosedDoor::read(a, b, reach, band)` that returns the door's typed section. `route_pose`, the offset lane and the import then dispatch on that value and never on kinds.

The cone×cylinder split is settled there too: either the value answers `Elsewhere(ConeCoaxial)` for the coaxial pose, as it does for cone×sphere and cone×torus, or every reader reads the value's built section. The `sectcone` item `route-pose-reads-oblique-cone-cylinder-on-its-closed-form` is the same split seen from the gate.

`PairRoute` itself is not restructured in PR 8527.

## The one remaining spelling

PR 8611 moves every pair the value reads elsewhere onto one door (`geom_brep::ClosedDoor`, `ClosedDoor::read`). Cone × cylinder is the one pair still dispatched by kind: `route_pose`'s `(Cone, Cylinder)` arms and `offset_derive`'s `coaxial_cylinder` read the coaxial closed form ahead of the value. The value builds every pose of the pair with general carriers. Reading it would refuse the import and offset on every countersink edge, while answering `Elsewhere` would refuse the booleans. Both readers keep the bypass until the value decides the coaxial pose itself: `work/shell/the-section-value-decides-coaxial-cone-cylinder.md`.

## Closed (2026-12-06, PR 8611)

`SectionRead::Elsewhere` holds a `ClosedDoor`, and `ClosedDoor::read` is the one dispatch, with a method per arm. `route_pose`, the offset lane's `closed_candidates` and the import's `served_pair` all dispatch on the door, never on kinds. `HeldRead` is gone. "Nothing classifies this cone pose" has one spelling (`CONES_UNCLASSIFIED`), and the anchor-lever rule has one spelling (`closed_door::DoorReach::about`, after PR 8639).

- One intended move: the gate reads coaxial cone×torus through `cone_torus_section`. It is non-monotone in tilt and errs on the safe side. It is recorded on SECTCONE's decided-twice item.
- The cone×cylinder spelling that remained is `the-section-value-decides-coaxial-cone-cylinder` (PR 8639).
- The offset lane's plane×cylinder second lever is P2 `the-offset-lane-reads-plane-cylinder-on-a-second-lever`.
- join.rs `conic_section_frame_at` still re-decides the elsewhere poses. That is filed on SECTCONE's germ-frame item.
