---
id: an-ellipses-root-in-closed-form-stands-farther-off-its-surface-than-the-searched-one
kind: issue
title: An ellipse's root on a wall or a ball is searched for, so over a box it is held as wide as the box: the closed form that a circle takes is read about the far centre
status: open
opened: 2026-12-28
priority: P2
cost: M
---

A circle's root on a wall that it is square to, or on a ball, is in closed form
(`crates/geom-brep/src/curve_face/circle_roots.rs`, `closed_roots`), so over a box each member's root lies on the wall by
identity. An ellipse whose residual is a first harmonic keeps the search (`conic_quadric.rs`, `is_its_harmonic`), and a
searched root is one number for the box: no box wider than about ε passes.

**Why it was left out.** Built with ellipses in, `an_arc_held_round_ellipses_roots_land_at_the_truths` went red: an
ellipse of semi-axis 30, held at its arc, had a root 1.9e-14 m off where the row allows 1e-14. The closed form reads the
residual about the far centre.

**The lead.** `ConicPoly::roots` (`crates/geom/src/curves/conic.rs`) already solves both placements of a conic, about its
centre and about its arc (`centred_roots`, `anchored_roots`). `FirstHarmonic` does not carry the polynomial, so the door
cannot ask it.

No document is known to need it. One that a user would draw makes this P1.
