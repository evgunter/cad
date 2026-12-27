---
id: a-touch-along-a-toruss-tube-circle-has-no-closed-sum-within-the-band
kind: issue
title: The closed sum of a tangent circle's two distances says nothing where the circle is a torus's tube circle
status: open
opened: 2026-12-27
priority: P3
cost: E
---

**The pose**: a pipe of radius `r = 1 ± h` and its elbow, a torus of ring radius 3 and tube radius
`r`, touching along the tube's circle. Handed to the touch as bare surfaces, it is left open at `h`
of 1e-8 and 1e-6; at 1e-10 the enclosure alone answers (the review of PR 11740).

`circle_distance::upper` (`crates/geom-brep/src/circle_distance.rs`) compares a circle with one coaxial
with the torus, and here the circle stands across the axis. The bound is true and of no use: the sum
is 5.41 m. `circle_torus::meridian_deviation` bounds a circle against this pose already.

**No document is known to stop on it.** A pipe swept round a bend with this radius free certifies
over ±1e-6 and ±1e-4, with the sum and without it, and the union of a pipe and its elbow is open on
other readings (`a-pipe-joined-to-its-elbow-leaves-a-piece-of-their-rim-open-at-every-useful-width-of-its-radius`).

**Closes when** `upper` takes the lesser of its bound and the meridian's, with this pose drawn in
`a_touch_is_shown_by_its_two_distances`, or a document that needs it is ruled out.
