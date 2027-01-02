---
id: a-rays-torus-quartic-is-formed-twice-and-its-turns-have-a-cubic-solver-of-their-own
kind: issue
title: A ray's torus quartic is formed twice, and its turns have a cubic solver beside the resolvent's
status: open
opened: 2027-01-02
priority: P3
cost: E
---

Found by both first reviews of PR 11880, in code that it adds.

- **Formed twice.** `topo::solid_contain::torus_ray`'s `TorusRay::crossings` asks
  `line_torus_roots` and then `line_torus_turns`
  (`geom-brep/src/curve_face/line_quadric.rs`). Each forms the same
  `LineTorusQuartic` and undoes its shift.
- **Two cubic solvers.** In `geom-brep/src/quartic.rs`, `depressed_quartic_turns`
  takes its first root from `cubic_largest_real_root` and then finds the other
  two by a formula of its own, on plain `f64`, leaving out a pair that rounding
  cannot tell from a double root. The first is generic and has one root to give.
  Neither doc says why one door could not answer both.

It costs no answer that is known. It is a second home for one formula, and a few
dozen operations a ray.

**Closes when** one door hands a line's roots and its turns off one quartic, or the
doc says why two are wanted. `oneround/torus-root-place` changes the same doors, so
it is done after that, or there.
