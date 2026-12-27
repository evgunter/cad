---
id: a-smooth-joint-whose-two-bends-agree-is-refused-with-an-ellipse-arc
kind: issue
title: An ellipse arc that runs smoothly into a curve of its own bend is refused
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P2
---

An ellipse arc that runs into the circle of its own end radius is a shape that a person
draws: a cam, a nose, a blend. It is sound, and `Profile::validate` refuses it at every
size and every ε, as `MeetingUndecided` on `EdgePairPose::CoplanarSubSide`. Found by the
second review of PR 10614.

**The input.** The quarter of the ellipse 1 by 0.5 from (0, 0.5) to (1, 0), then the arc
of radius 0.25 about (0.75, 0), and lines round to the start
(`a_smooth_joint_whose_bends_agree_says_to_change_a_radius`,
`crates/profile/tests/ellipse_pairs.rs`).

**How near the bends must be.** Loops that validate of 18 a cell, 1 cm to 10 m, ratios
0.9 to 0.1, by the circle's radius over the ellipse's own there. An ellipse for the
partner gives nearly the same. The reviewer's count, at `3ac4a54be2`:

| Radius over the ellipse's own | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| 0.5 | 15 | 18 | 18 |
| 0.9 | 11 | 18 | 18 |
| 0.99 | 3 | 14 | 18 |
| 0.999 | 0 | 6 | 10 |
| 1 | 0 | 0 | 0 |

**The cause.** Two curves with one tangent and one bend at a point part there as the
cube of the distance or slower, so they stay in the band of each other for a while. The
ellipse arm (`coplanar_ellipses`, `crates/geom-brep/src/curve_pair/pose.rs`) subdivides
one conic's level on the other and makes no use of the meeting that the spans' ends
found, so no piece about the joint is certified. The sharp cusp has the same cause:
[`two-ellipses-that-stay-within-the-band-beside-a-joint-refuse`](two-ellipses-that-stay-within-the-band-beside-a-joint-refuse.md).

The refusal is loud, and it says that the two run too close beside their joint, and to
change a radius there or draw the two as one arc.

**Closes when** the input above validates at each ε, and a loop whose arcs cross again
beside such a joint does not.

## Closed (2026-12-27)

The two legs run on through their corner, on two sides of a line across it, and the
reader asks that of a pair it refuses (`InOnePlane::meet`,
`crates/geom-brep/src/curve_pair/plane.rs`). The input validates at each ε, and so does
every cell of 1 cm to 10 m, ratios 0.9 to 0.001 and radii of 0.5 to 1.1 of the ellipse's
own, and from an end radius of 40 ε, down to an arc that bows by 10.5 ε. Each leg is
halved by its own bend, so a short one beside a long one is read. A circle that runs round
and crosses the arc again is refused
(`a_smooth_joint_of_any_two_bends_validates_unless_its_arcs_cross_again`,
`crates/profile/tests/ellipse_pairs.rs`).

A joint still comes to the refusal's words where its two arcs come near each other again
farther along, so they speak of that as well as of the fold.
