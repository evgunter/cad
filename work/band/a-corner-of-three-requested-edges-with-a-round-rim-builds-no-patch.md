---
id: a-corner-of-three-requested-edges-with-a-round-rim-builds-no-patch
kind: issue
title: blend: all three edges of a corner refuse where one is a round rim: the ball at rest there stands on a curved wall
status: open
opened: 2026-12-25
priority: P1
cost: H
refs: [a-round-rim-ends-at-no-mitre-and-no-patch]
---

Two requested edges meet at a corner where one goes about a circular rim
(`crates/sweep/src/blend/seam.rs`). With the corner's third edge
requested too, they refuse. A person who rounds a half-disc plate all over
meets this: its top rim builds, and each upright edge builds alone.

Measured on the half disc of radius 1 and height 1 at 0.1, its top rim and
one upright edge requested:

- the fillet refuses `UnsupportedChain` (`admit::open_link`, "an open link
  is not plane–plane, ruled, or a band of revolution with both ends
  built");
- the chamfer refuses `ChamferArmUnsupported`, since the upright edge
  itself has no strip: a cylinder and a plane along its ruling.

**What it takes.** The fillet's ball at rest touches the flat face, the
flat wall and the round wall, so its centre is `r` in from a plane, a
plane and a cylinder: the crossing of the two spines, in closed form. Each
band ends on a circle of that ball, and the patch is a sphere triangle, as
between three planes. The corner's plan (`corner_plan`, `CornerFaces`,
`corner_ball`) and the reach read three planes today. The chamfer waits on
its strip along a ruling first.

## Read 2026-12-26 (nothing run)

Where three planes are assumed behind the first refusal: `open::planar::corner_plan`
takes each support's normal from `outward_of` and refuses any face without one
(`CORNER_SUPPORT_NOT_PLANAR`), for both verbs. `arms::corner_ball` then solves
the centre by Cramer's rule on three fixed normals, and `corner_plan` gets each
foot as the centre plus that normal times the radius. On a round wall the
normal at the foot is not the one at the vertex, so both the centre and that
foot need another form. The reach makes the same `corner_ball` call from the
normals at the vertex. So lifting `admit::open_link`'s refusal alone reaches
the next one.
