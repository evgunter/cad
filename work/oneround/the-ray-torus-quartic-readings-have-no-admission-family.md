---
id: the-ray-torus-quartic-readings-have-no-admission-family
kind: issue
title: the ray×torus quartic's readings in solid_contain have no admission-floor family test
status: closed
opened: 2026-12-18
closed: 2027-01-02
pr: 12486
---


`crates/geom-core/tests/admission_families.rs` holds one test per family of posed readings under the new floor (`ADMISSION_FLOOR = 32·u·D`), each reading the generic formula at `Interval` on inputs a diagonal apart. The ray×torus quartic of `crates/topo/src/solid_contain.rs:146-158` (`line_quadric_torus_disc`, `_shape`, `_depth`, `_odd`, `_split_lead`, `_split`) is not among them: its discriminant is metered over `(R + r)¹¹` and read exactly on the coefficients, and the coefficients themselves are the reading whose rounding the floor must cover. None of the eight families (sphere–torus gap, ruled cylinders, cone–sphere, cone-apex–torus, coaxial tube, circle–torus meridian, segment–circle, plane incidence) has that shape: a monic quartic's coefficients in the ray parameter, at a torus a diagonal from the origin.

What is owed: a family test for the quartic's coefficients (or a showing that the exact read on f64 coefficients needs none, because the decision is taken on the rounded coefficients as data), measured in u·D against the 32 the floor allows.

Found by the implementer of `the-admission-floor-is-a-distance-budget-at-the-box-diagonal`, which lists the families it built in its PR body.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
So there is no reading of coefficients to hold to the floor.
