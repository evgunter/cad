---
id: two-whole-tangent-planes-on-one-plane-refuse-though-their-bends-part-them
kind: issue
title: Two whole tangent planes on one plane refuse at a self-touch, though their bends part them: a ball on its own solid's floor
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by EMBEDGATE's diagnosis of the unread self-touches. The unit ball
poled `+y`, united with a brick whose post pierces it, touches its own
solid's floor at the pole
(`sweep/tests/a_ball_resting_at_a_point_builds_its_closed_forms.rs`,
`a_crossing_beside_a_touch_at_the_pole_builds_and_its_pinch_is_unread_at_rest`).
One vertex, one edge (the seam, a spur) and one face stand on the inside of
one plane face. The ball stands `r²/2` off the plane in every direction, so
the two are apart. Tier 3′ answers `Curved(Unreadable)`: the sheets lie on
each other to first order (`rest::sectors_material`), and
`second_order::pair` reads a wedge, never a full turn.

## A reading that settles it

The gap `q` of the two sheets is a quadratic form on their one tangent
plane. Definite over the whole turn, it holds one side; indefinite, the
sheets cross; zero along a line, it is not decided at this order. A
prototype that reads it (`q(u)`, `q(v)` and the determinant positive) rests
the body at ε 1e-9.

## Why it is a design question

`crates/topo/src/link/README.md` says of the first order: "Two whole tangent
planes on one plane refuse." The prototype turns four rows of
`crates/topo/src/link/tangent_rows.rs` that pin it, each from refused to
resting:

- `a_tangent_link_reads_only_the_coincidences_its_faces_keep` (two balls);
- `a_sphere_poles_whole_plane_reads_by_its_first_order_at_any_tilt`
  (kissing, and a ball in a wider socket);
- `two_whole_planes_are_read_one_plane_either_way_round`;
- `a_frame_direction_opposite_the_normal_turns_no_fan`.

The third is not only a matter of re-pinning: its two planes lean apart by
an angle that one reach reads past the band and the other inside it, so a
reading there has to charge that lean.

## What it would free

Nothing on the gate by itself. With the sides passed over, the embedding
question refuses the body on its pair budget, the ball's face against the
floor.
