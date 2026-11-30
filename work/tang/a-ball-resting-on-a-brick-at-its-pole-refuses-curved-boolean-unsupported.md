---
id: a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported
kind: issue
title: A ball resting on a brick at its pole vertex refuses CurvedBooleanUnsupported { Sphere } at every op, both orders
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-11-30
branch: tang/ball-on-brick-pole
pr: 7905
---


Found by a circle-kiss designer probing main 5c8dcc4210 (2026-11-30), off its question. Filed by the TANG orchestrator; not re-measured.

## Measured

A ball of radius 1 at the origin, poled +y, on a brick whose top is at y = −1, so the touch point is the ball's pole vertex. Every op in both operand orders refuses `CurvedBooleanUnsupported { Sphere }`. No row was found for it. It may be the pole vertex rather than point touches in general: probe the ball turned so that the touch is interior to its face before scoping a fix.

## Why P1

A ball resting on a plate is an everyday pose (verb breadth, `work/README.md` Priority), and its answer is closed form: ∪ is two solids touching at a point, ∖ returns the operand, ∩ is empty.

## Measured again (2026-11-30, branch `tang/ball-on-brick-pole`)

The filing's pose reproduced, and it is point touches in general, refused at four layers. Every op, both orders; the default ε, 1e-6 and 1e-12 agree on each.

| pose | refusal | raised at |
|---|---|---|
| ball poled `+y` on the brick (the pole) | `CurvedBooleanUnsupported { Sphere }` | `vtxfac::unglued_flat_sector`: the pole's one sector lies flat on the plane and the pair is not glued |
| ball poled `(1, 2, 3)` or `+z` on the brick | `Escalated { Sphere(AgainstPlane) }`, margin 0.0 decided `Zero` | `ops::sphere_extent_scan`: the section certificate's touch is inside both faces (R-tan) |
| two balls outside one another, touch inside both faces | `Escalated { Sphere(Apart) }`, margin 0.0 | the same scan's sphere arm |
| ball on a cylinder's wall, on a torus | `FallbackExtentUnsupported` | `ops::section_extent_pass`, R-tan |

One cause under the first three: D10 glues a margin decided `Zero`, and the glue door read a tangency only along a line or a rim, so a tangency at a point was decided by nothing and each later stage refused what it met.

## Closed (2026-11-30)

`boolean/point_touch.rs` decides a point touch at the declaration door on the lanes the at-rest census confirms one on, a convex sphere on a plane and two convex spheres outside one another: the gap decided `Zero`, `κ_rel` definitely positive, and the near band placed inside both faces, or inside the plane's face with the point at a vertex of the sphere's. It records the decision, the section certificates answer the pair without its section, the vertex pass reads the pole's sector outside on it, and an n-ary fold step is given it.

Each pose is its closed form in every op and order at the three ε: ∪ two solids with the touch's one record (the pole's vertex on the face, or the two faces), confirmed by `validate_pseudomanifold`, at the summed volume; ∖ the operand; ∩ empty. Pinned in `crates/sweep/tests/a_ball_resting_at_a_point_builds_its_closed_forms.rs` and `crates/sweep/tests/extent_scan_off_face_tangency.rs` (`a_point_touch_on_both_faces_builds_on_a_plane_and_between_two_balls`).

What stays refused, each typed and on its own row:

- a ball on a cylinder's wall or a torus: `a-ball-touching-a-cylinder-wall-or-a-torus-at-a-point-refuses`;
- two balls pole to pole, a brick's corner on a ball: `two-balls-touching-pole-to-pole-refuse-at-the-crossing-layer`;
- a touch within its near band of a face's boundary: `a-point-touch-within-its-near-band-of-a-face-boundary-refuses`;
- a ball in a spherical bowl: `a-ball-resting-in-a-spherical-bowl-refuses-spheres-meet`;
- a touch on the ball's seam meridian away from its poles: `a-point-touch-on-a-balls-seam-meridian-refuses`;
- a ball clamped between a floor and a lid of one body reads undecidable at tier 3′: CENSUSREAD's `a-ball-clamped-between-a-floor-and-a-lid-of-one-body-reads-census-undecidable`;
- one solid pinched at a ball's pole reads undecided at tier 3′: evidence added to CENSUSREAD's `a-self-touch-at-a-vertex-a-seam-passes-through-is-unreadable`.
