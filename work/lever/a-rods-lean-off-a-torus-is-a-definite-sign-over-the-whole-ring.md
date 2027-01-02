---
id: a-rods-lean-off-a-torus-is-a-definite-sign-over-the-whole-ring
kind: issue
title: A rod or a ball is shown to touch a torus along no curve by a sine read over the whole ring
status: open
opened: 2027-01-02
priority: P3
cost: E
---

Found by the sweep of what main gained before it was merged into the
definite-sign branch (`lever/main-merge-2`), by reading.

`shown_off_every_tube_circle` (`crates/geom-brep/src/pair_section/torus.rs`)
answers that a cylinder and a torus touch along no curve where the cosine of
the rod's axis to the torus's axis, levered from the rod's nearest point over
the whole ring (`lever(at, ring.ball())`), is decided past the band. The ring
bounds the faces from outside, so the lever is an upper bound on how far a
face of either carrier stands from that point, and a definite sign at it is
not shown of any point of either face: a fillet that is a short piece of a
large ring can lie within the band of a rod along its whole length, and the
two carriers still read apart.

It answers a question about the two carriers, and as that it is right. What
its caller (`coaxial_tangent`, `crates/geom-brep/src/pair_section/coaxial.rs`)
takes from it is that no curve is to be listed, which then holds of the faces.

- Not shown reached by a wrong body.
- The cure is the branch's rule: a point of a face known past the band, or
  the faces' own region as the lever from below.
