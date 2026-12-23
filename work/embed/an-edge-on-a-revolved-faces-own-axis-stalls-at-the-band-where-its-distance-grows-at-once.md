---
id: an-edge-on-a-revolved-faces-own-axis-stalls-at-the-band-where-its-distance-grows-at-once
kind: issue
title: An edge on a revolved face's own axis stalls at the band beside the apex it starts at, though its distance to the face grows at a fixed share of the way along
status: closed
opened: 2026-12-23
priority: P0
cost: M
closed: 2026-12-23
pr: 10102
branch: embed/rest-on-the-axis
---

Found by the rest ask as wired on `embed/rest-ask-wired`
(`crates/topo/src/clearance/part_distance.rs`, `ask`): it refuses a valid
body, so the wiring waits on it.

**The body.** `a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:8316`): a
triangle with a leg on the axis, revolved. Its axis edge starts at the
apex, on what a wedge plane and the cone share, and is asked against the
cone.

**What is read.** Half-angle 45°. The edge leaves the level at chord
1.56e-8 by closed form, and its head stops there, so the head is right.
The rest truly clears: its distance to the cone is 0.71 of the way along
from the apex. It refuses `BandGap`, stalled after 256 idle cuts
(`STALL_CUTS`) with its low end at 0.
- The placement has nothing to read: every point of the axis has a circle
  of feet on the cone, and no one nearest.
- The cells at the apex hold the apex, and halving them by their real size
  in place of their chart's does not mend it (tried in a scratch build).
- `embed/rest-feet-run` is not expected to reach it, by the same want of a
  nearest foot. Not yet run together.

**The lead.** On such an edge the cone's own forms are exact. For a point
`h` along the axis from the apex and `rho` off it, the distance is
`h·sin(a) − rho·cos(a)`, `a` the half-angle, and here `rho` is 0 up to
rounding. A floor read from the stretch's axial part and its radial part,
each enclosed over the stretch, gives 0.71 of the way along at once, for
the whole rest and with no cut. `signed_forms` (`part_distance.rs:78`)
reads the same two lines, but of a point or of a box, and a box about a
slanted stretch is as wide across the axis as the stretch is long.

**Which faces share it.** An edge on the axis of a face of revolution,
starting where the face meets its axis:
- a cone, from its apex: the case measured;
- a spindle, through its pole: near the pole it is a cone, so the same
  forms hold to first order, and the distance to the whole circle its
  meridian is an arc of is a bound from below along the axis;
- a sphere, through a pole: the distance is the way along itself, and only
  the chart is singular there. It has a closed form already
  (`carrier_distance::distance`), so it may not stall. Not run.
A ring torus and a cylinder do not meet their axes.

**Priority: P0.** The rest ask cannot be wired while it refuses a body that
holds on main, and EMBEDGATE's P0 gate waits on what waits on that ask.

**Tier: single, full, letter M** (EMBED orchestrator, 2026-12-23, before any
draw): a reading from below on a closed form.

## Built (2026-12-23, `embed/rest-on-the-axis`)

`off_round_along` (`crates/topo/src/clearance/part_distance.rs`), one more
floor in `piece_of`. The distance to a surface of revolution is a function of
the offset from its axis and the height along it (`geom::cover::Meridian`),
and both are enclosed along the stretch from quantities affine in the point, so
the axis is no special place. It serves a cone, a cylinder, a ring torus and
either sheet of a spindle, and any edge whose derivative encloses.
An arc is read jointly in the two by its own angle (`geom::cover::arc_forms`),
through the same closed forms, off a spindle's sheets too.

- **The body.** With the ask wired (a scratch merge of `embed/rest-ask-wired`
  and this branch), `a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex`
  passes, and fails with this one reading switched off.
- **On main's bodies.** With the reading off and then on over 10,895 readings
  of 45 rows with a cone, a spindle or a rest in them, no answer moves. 54
  readings differ, all clear in fewer pieces, on two bodies: a cone's top across
  a box's edge at its apex, and the caps of a cone's cavity (5 pieces to 1).
- **Which surface needs which reading.** On the axis of a cone or a spindle no
  other floor reads anything. Beside the axis of a cylinder or a ring torus a
  segment was read already, by the level the surface stands at; there both
  readings gain on arcs in planes tilted to the axis, and this one on some
  splines. Off a sphere the level reads every segment, arc and cubic tried
  (10,500 of them) as well as either reading does, so neither reads a sphere.
  `each_half_plane_reading_clears_what_no_other_floor_does` holds a stretch
  for each surface and reading.
- **Where it does not clear and the trim would.** It is a distance to the whole
  carrier. An edge on the axis on the far side of the apex from the face's nappe
  stands `|h|` from the face and reads `|h| sin a`. A spindle's is to the whole
  circle: inside an apple's pole and outside a lemon's tip the sheet's nearest
  point is the pole, which is farther (at `R = ±0.4`, `r = 1` the reading is
  0.917 of the distance). The later readings then read it as before.
- **Cost.** By instructions counted, on and off, before the sphere was left to
  its level: with the arc's new surfaces in both, two sweep rows move by +0.09%
  and -0.003%; with those switched too, on two bodies with no edge near an axis,
  by +0.0013% and +0.0006%.
