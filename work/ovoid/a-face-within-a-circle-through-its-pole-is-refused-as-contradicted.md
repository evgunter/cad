---
id: a-face-within-a-circle-through-its-pole-is-refused-as-contradicted
kind: issue
title: A spheroid face bounded by a circle through its pole is refused as SenseContradicted
status: open
opened: 2027-01-02
priority: P3
cost: M
---

The larger part of a spheroid that a circle through its south pole cuts off,
its plane leaning 0.7 off the axis, is refused as
`PropsError::SenseContradicted` by both duals and by the certified quadrature.
It is so at every ratio from 1e-6 to 1e3, one to one among them, and on one
random face of 90. The face is real and its loop is run the right way. The
smaller part, and the circle 1e-6 to either side of the pole, are read.

Found by the review of PR 12425, whose draws they are. The bit is asked in
`sphere_region`'s side question (`crates/geom-brep/src/props/curved.rs`),
which the sphere's own faces ask too. Whether a sphere's face is refused so
was not run, and the cause was not traced.

**True when done.** Such a face is read, on a sphere and on a spheroid, or the
refusal names what it could not decide.
