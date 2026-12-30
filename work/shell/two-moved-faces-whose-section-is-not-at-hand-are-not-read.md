---
id: two-moved-faces-whose-section-is-not-at-hand-are-not-read
kind: issue
title: Two moved faces that share an edge are not read for crossing where their section is not at hand
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Two moved faces that share an edge are read for crossing anywhere else by their
surfaces' whole section (`crates/topo/src/walls_meet.rs`, `section_of_pair`). Where
the section is not at hand they are passed over, and a move that carries one
through the other answers `Ok` at `f64`, as it did for every pair before. That is:

- a pair with a spline wall. `geom_brep::pair_section::serves` has no arm for
  one, so a hole through a lofted or swept wall is not read;
- a pair whose section only a march gives, where that does not run to its end
  over a ball that holds one of the two faces, twice tried, or at a scalar that
  has no march.

A pair whose surfaces are tangent somewhere is passed over too, since no section
carries a tangency. Of the kinds here only a cone and a torus on one axis can cross at
an edge and be tangent along another curve.

Two flat faces are the shell's own reading (`shell::walls_cross`), and a move
of a face that is no shell reads none.

No body that crosses so has been built.

**What would close it.** For a spline wall, the section that the edge's own door
reads (`SectionLaneOf`), whole. The cavity gate at `f64` reads every pair
(`work/shell/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`).
