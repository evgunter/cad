---
id: a-quarter-ball-on-a-rod-leaves-one-belly-open-where-its-faces-are-settled
kind: issue
title: A quarter ball on a rod leaves one belly reading open over a box, where the Boolean settles an edge's point in a face
status: open
opened: 2026-12-25
priority: P1
cost: E
---

**Measured** with a rod of radius 1 and a quarter turn of a unit ball on its cap, joined as a
document, the rod's length 2 free within a half-width `h`, at ε 1e-9.
`EdgeFacePose::BellyGraze` is open once at `h` of 1e-6, 1e-4 and 1e-3, with the enclosure
`[-h/2, h/2]`. At `f64`, and at `Interval` with no width, nothing is open. A quarter bell does
not meet it.

**Who asks**, by trace: `settle_in_face` (`crates/topo/src/boolean/reduce.rs`) puts a point
in a face, and the readings of a conic against a plane that stay in band are made there and
in the walk it calls (`containment::carrier_walk`, `arc_crossings`). Nine are made over the
box, and one is left on the record. Not read: which of them it is, which point and which face,
and whether the answer rests on it. A plane that only touches the arc at every length of the
rod, and moves with the length, reads so.

**Closes when** the document leaves none open and certifies a leaf of positive width, or the
reading is shown to be one that the answer needs.
