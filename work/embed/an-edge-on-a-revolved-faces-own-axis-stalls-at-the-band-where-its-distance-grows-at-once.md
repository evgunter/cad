---
id: an-edge-on-a-revolved-faces-own-axis-stalls-at-the-band-where-its-distance-grows-at-once
kind: issue
title: An edge on a revolved face's own axis stalls at the band beside the apex it starts at, though its distance to the face grows at a fixed share of the way along
status: open
opened: 2026-12-23
priority: P0
cost: M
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
  forms hold to first order, and the distance to its circle in the
  half-plane is exact along the axis;
- a sphere, through a pole: the distance is the way along itself, and only
  the chart is singular there. It has a closed form already
  (`carrier_distance::distance`), so it may not stall. Not run.
A ring torus and a cylinder do not meet their axes.

**Priority: P0.** The rest ask cannot be wired while it refuses a body that
holds on main, and EMBEDGATE's P0 gate waits on what waits on that ask.

**Tier: single, full, letter M** (EMBED orchestrator, 2026-12-23, before any
draw): a reading from below on a closed form.
