---
id: a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots
kind: issue
title: A spline's or a spiric's edge against an elliptic cylinder's face has no reading, and a round edge's touch of the wall no name
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [a-round-edge-has-no-lane-against-an-elliptic-cylinder]
---

Cut from `a-round-edge-has-no-lane-against-an-elliptic-cylinder` on
2026-12-25.

**A round edge's roots are read.** A circle's or an ellipse's span that is not
shown clear of the wall is walked on the wall's own form along it, a
trigonometric polynomial of degree two
(`crates/geom-brep/src/conic_distance.rs`, "The step on an elliptic wall"), and
every root of a random family is found against a sampled oracle at ratios of the
semi-axes from 1 to 100
(`crates/geom-brep/src/curve_face/conic_elliptic_rows.rs`). A slab whose bore
crosses a leaned post, its rims with it, meets the post in what the circles'
lens leaves
(`crates/sweep/tests/a_box_and_a_leaned_wall_combine_as_their_twins.rs`).

What is left:

- **A touch is not named.** The walk leaves a stretch about a double root
  unread, so a round edge that touches the wall refuses, as one that touches a
  round wall in an oblique pose does. A plate with a hole that touches a leaned
  post refuses for it.
- **A spline's or a spiric's span has no reading at all**
  (`Door::EllipticCylinder` is unbuilt for both in
  `geom_brep::curve_face::route`), not even of one that lies on the wall. A
  spline's composite would read it on the round image, whose form it composes
  for the certificate (`pcurve_cache::projected::form_frame`), its margins
  mapped back.

**Cutting twice meets the second.** After a cut of one leaned post by another as
wide, a round rod through the result refuses in about half the random cases,
`EdgeInFace { gap: CarrierUnread }` among them, where a box builds. The edge that is
not read is taken to be the rod's spline section against a leaned wall; that was
read in the code and not traced.

## Done when

A plate with a round hole touching a leaned post is united with it and cut by
it, against closed forms; and a spline's span is read against the wall's face:
one that crosses it, one that lies on it, and one clear of it.
