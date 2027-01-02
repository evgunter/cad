---
id: a-spheroid-face-with-an-edge-aslant-is-not-measured-at-a-dual
kind: issue
title: A spheroid face with an edge aslant is not measured at a dual
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2027-01-02
pr: 12425
---

A spheroid face with an edge that is no parallel and no meridian is
measured by the certified quadrature
(`crates/geom-brep/src/props/curved/spheroid/aslant.rs`), which reads
brackets. A dual has none, so its walk holds no quadrature lane and takes
the closed form, which refuses the face by its kind
(`PropsError::KindUnbuilt`). So a body cut from a spheroid by a plane
square to no axis has no derivative of its volume or its area in a
parameter. A face of parallels and meridians has both.

The volume needs no quadrature: it is `c/a` times the sphere face's
shape term at any plane section, a closed form that a dual reads. The
area's derivative is an integral along the edge like the area's own, of
`∂ω/∂κ` and of the edge's motion against `w`.

**True when done.** Both carry their derivatives, held against
differences of the certified measure at ratios to 100:1 both ways.

## Closed

A dual reads every edge by one rule over the circle that the edge itself is
carried back to (`crates/geom-brep/src/props/curved/spheroid/rule.rs`), and
its value stays the closed form's bit for bit where there is one. What holds
it is `crates/geom-brep/tests/a_spheroid_face_carries_its_rates.rs`, against
difference quotients held to the certified measure: parallels, meridians and
sections aslant, each turned and moved, and the spheroid's radii, centre and
axis, to 100:1 both ways. On a cut body it
is `a_dual_measures_a_spheroid_cut_aslant` (`crates/sweep/tests/a_cut_spheroids_body_is_measured.rs`).

**What is left.** The rule's panels are charged to no budget, and what it
misses is in no enclosure:
`a-dual-enclosure-leaves-out-what-the-spheroids-edge-rule-misses`. The rows
over every number of every face are in the slow set, which a change to
`rule.rs` alone does not run until the night. In the fast set one rectangle's
rate, with its numbers moving at once, answers for the axis, the centre, the
side and an edge's direction. Rows of their own answer for the slack, a
meridian's tilt, a side in the band and edges that meet.
