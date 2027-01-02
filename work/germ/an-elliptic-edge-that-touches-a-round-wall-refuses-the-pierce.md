---
id: an-elliptic-edge-that-touches-a-round-wall-refuses-the-pierce
kind: issue
title: An elliptic edge that touches a round wall refuses every operation: the pierce door reads the touch and carries none
status: open
opened: 2027-01-02
priority: P1
cost: M
---

## What a user meets

A round post cut aslant carries an ellipse round its slanted cap. A round bar
square to the cap, whose side comes up to the flat end of that ellipse, cannot be
joined to the post, met with it or cut from it, whether it touches the edge from
inside the post or from outside it. Each operation refuses
`CurvedPierceUnsupported` on that edge.

## Measured

`f64`, at ε 1e-9, 1e-6 and 1.37e-12. A post of radius 1 whose cap leans 0.5 rad, and
a bar of radius 0.3, at the high end and the low end of the cap. With the bar at the
touch, and 0.5 ε and 0.9 ε off it, every operation refuses. With it 20 ε off, to
either side, all of them build, and the volumes add up.

The curve × face table answers the touch: `cross` gives one `MeetingKind::Touch` on
the edge, with its place (`geom_brep::conic_distance`'s `turned`, the pose that
reads a conic by its distance from a round wall). The pierce door is what has no arm
for one, on an elliptic edge as on a straight one
(`a-box-edge-that-touches-a-cone-at-its-sections-vertex-refuses-the-pierce`).

`crates/sweep/tests/a_slanted_rim_grazes_a_round_wall.rs` holds both: the refusal at
the touch, and what builds beside it.

A circular edge is refused the same way: a round boss set into a bored ball, its
rim touching the edge where the bore meets the sphere
(`a_boss_rim_tangent_to_a_beads_wrap_edge_refuses_before_the_join`).

**Done when** an edge that only touches a round wall is no crossing of it, and the
three operations build at the touch, or refuse as a contact that the user is told of.
