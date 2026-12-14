---
id: a-periodic-charts-g1-corner-of-two-curves-gets-no-reading-before-the-order-two-reading-is-tried
kind: issue
title: On a periodic chart a corner of two curves with an undecided lean (a G1 joint or a straight angle) gets no reading before the order-two reading is tried
status: open
opened: 2026-12-07
priority: P3
cost: C
---



## Finding

From the EMBED unit `a-straight-angle-corner-of-one-face-is-read-one-order-up`
(branch `embed/corner-order-up`, 2026-12-07, gate env, ε = 1e−12).

`reading_in` (`crates/topo/src/injective.rs`), its curved-edge arm: on a
chart that reads no runs (`runs_through` false, a periodic chart), a
curved next edge gets `Reading::Curve` only where the two curves' lean
is decided (`lean() == Some(Lean::Decided)`). A G1 joint or a straight
angle, whose lean is undecided, gets no reading. `leaves_curve`, which
now reads such a corner at order two (its height's bend over the piece
at the vertex, the depth within ε), is never asked there.

**Measured with the guard lifted** (the same arm with the lean test
dropped on that chart):

- Bodies reach the guard: 28,180 denials in
  `self_intersection_proves_injectivity::a_nodes_corners_hold`,
  `a_nodes_lens_is_parted_by_its_pencil` and
  `the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`,
  and 58 in four topo presentation rows. All of them read lean
  `Undecided`.
- In those three bodies, lifting changes nothing: all pass either way,
  the crossing rods' 40 door verdicts stay `Embedded`, and the order-two
  reading lets no walk through.
- In topo, two pins of the guard change:
  `a_g1_joint_of_two_curves_on_a_cylinder_is_typed_unread_at_every_depth`
  reads `Of` at cells of half-side 0.005, and
  `a_next_curve_tangent_to_the_shared_one_is_not_read_alone` is read alone.

So the guard stays: no body it holds back is presented by the order-two
reading. Lifting it is this program's call, with those two pins restated,
once a body needs it.

It stays at P3, unlike the arc rim's second derivative (P4): bodies do
reach this guard, tens of thousands of times in three body rows, so the
first body that needs the corner read is one the program already builds.
