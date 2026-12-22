---
id: the-at-rest-containment-check-has-no-sphere-lane
kind: issue
title: the at-rest quieting rule's containment check has no lane for a sphere Gap pair or a non-planar, non-cylindrical overlap face
status: closed
opened: 2026-10-10
priority: P1
cost: M
closed: 2026-12-22
branch: coincide/at-rest-sphere-lane
pr: 9746
---


Found by stage 5 B (`interference-at-rest-is-a-finding`). The quieting
rule decides "every face bounding the overlap lies between the carriers
of an asserted pair" by building the region past each asserted carrier
as a solid and intersecting it with the overlap
(`crates/editor-core/src/checks/at_rest.rs`, `beyond` and `crossing`).
`beyond` has arms for a plane (a box past it) and a cylinder (the solid
cylinder inside a bore, the tube outside a pin) only.

Two cases refuse, so the finding is `Unlocalized::Containment`: loud,
and nothing quiets it. That is the safe direction, but a correctly
asserted fit cannot be quieted.

- **A sphere `Gap` pair** (a ball pressed into a socket). `Gap` has the
  arm, so the assertion holds and is a candidate. But `beyond` has no
  ball or shell to build, and `reach_of` (`eval/measure.rs`) does not
  bound a sphere face, whose cap bulges past its rim circles.
- **An overlap face that is neither plane nor cylinder** (a fillet's
  torus, a cone). `reach_of`'s boundary-walk bound is stated for plane
  and cylinder patches only.

The fix wants a sound reach bound for those surfaces (a sphere face
lies within its sphere's ball) and a revolve-built ball and shell.

## Closed

2026-12-22, on `coincide/at-rest-sphere-lane` (cross-program sitting).

- **A sphere `Gap` pair**: `beyond` (`checks/at_rest.rs`) has a sphere
  arm. The region past a socket's carrier is the ball inside it, past
  a ball's the shell outside it (out to the radius plus the overlap's
  reach from the centre, padded), each revolved a full turn about the
  carrier's own axis in a sketch plane turned by its chart, so the
  region's poles are the carrier's. A ball pressed into a socket
  (concentric, off centre inside its interference, or with its poles
  turned off the socket's), into a shallow dimple, or into a plate's
  top now quiets under its `Gap`. Where the two parts' seams meet on
  the overlap's boundary it stays loud, ATREST's
  `a-press-fit-of-two-revolves-with-aligned-seams-is-never-quietable`.
- **An overlap face neither plane nor cylinder**: already answered on
  main before this sitting. `reach_of` (`eval/measure.rs`) reads
  `topo::face_cover`, which bounds a cone, a sphere, a torus and a
  spline face. Pinned here by a press fit whose overlap a chamfer's cone
  bounds, quiet under the bore's `Gap` (green on main without this
  change too).

Pinned by `intent_s5_c_quietable::a_ball_in_a_socket_is_quietable`
(was `a_ball_in_a_concentric_socket_is_not_quietable`; three poses, each
quiet in both role orders), `a_ball_in_a_shallow_dimple_is_quietable`,
`a_ball_pressed_into_a_plates_top_is_quietable` (all red on main), and
`a_press_fit_ending_in_a_chamfer_is_quietable`. The region's loud
direction is pinned by `an_overlap_past_a_spheres_carrier_is_loud`: a
post in the socket's cavity, and a dome under a block sunk into its
plate, each under a holding `Gap` over the spheres, turn green if the
region is built too small or off its carrier (checked by mutation).
`two_revolves_with_aligned_seams_are_loud_today` pins ATREST's
aligned-seams defect.

`Unlocalized::Containment` keeps no fixture: the quieting rule asks the
region only of faces `opposed` reads in a pose, which are planes,
cylinders and spheres, each with an arm, and `reach_of` bounds every
face kind. What still turns a finding `Containment` is a refusal of the
region's own build or of its intersection with the overlap, a kernel
refusal no fixture can choose to provoke.

Sweep: carrier dispatches in the at-rest check (`Carrier::`,
`Surface::`, `face_surface(`) find `beyond` alone, fixed; the reads by
other names (`face_carrier_kind`, `measure::pose`, `gap_value`), which
that pattern cannot match, already read a sphere (`pose_kind`,
`opposed`, `gap_sign_as`), and a cone or torus pair is read in no pose,
so it stays loud by the rule's own text. The duplicate on ATREST,
`the-containment-check-has-no-sphere-lane`, closes with this one.

Found while building the cone fixture and filed on ATREST:
`a-press-fit-of-two-revolves-with-aligned-seams-is-never-quietable`
(the seams' crossing keeps the fit loud; the cone row turns its pin a
quarter turn to stand clear of it).
