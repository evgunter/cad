---
id: a-corner-of-three-requested-edges-with-a-round-rim-builds-no-patch
kind: issue
title: blend: all three edges of a corner refuse where one is a round rim: the ball at rest there stands on a curved wall
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: H
branch: band/round-rim-corner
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

## Closed

The fillet builds. The ball at rest stands one radius below the crossing of
the two rims' trims, which the two-edge corner already reads
(`battery::round_corner_at`, `band_end::RoundCorner`), so `corner_plan`'s
carve takes it with the sphere charted at the foot on the flat face: a torus's
end circle is then a row of both charts. The struts to the corner run across
the round walls and the corner's fusion retires them whole, as it does
between planes. Held to Steiner's formula for the ball moved about inside the
prism (`crates/sweep/tests/band_round_patch.rs`).

The walk of the chain closed a ring that comes back to a corner of three
requested edges, whose junction it does not hold: a teardrop's top rim with
its tip refused "the body is not intact there", for either verb. It builds.

What is left has rows: the chamfer's upright
(`chamfer-over-an-upright-edge-of-a-round-wall-has-no-strip`) and its patch
(`the-chamfers-corner-patch-over-a-round-wall-is-not-built`), an upright that
rounds unlike the rims (`a-mixed-corner-with-a-round-rim-builds-no-link`), and
the largest sizes (`a-round-walls-clearance-is-read-by-chords`).
