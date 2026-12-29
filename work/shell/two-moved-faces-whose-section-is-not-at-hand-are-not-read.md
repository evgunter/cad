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
- a pair that only a march gives, where the move did not follow the section
  whole (`replace_face::read_across`, "near the edge"): two cones, or a cone and a
  cylinder, whose rulings share a direction, and a loop too thin for its march;
- the same pair in `offset_axial`, which marches nothing.

Two flat faces are the shell's own reading (`shell::walls_cross`), and a move
of a face that is no shell reads none.

No body that crosses so has been built.

**What would close it.** For a spline wall, the section that the edge's own door
reads (`SectionLaneOf`), whole. For the rest, the section over a ball that holds
one of the two faces, which is enough: a crossing is in both. The cavity gate at
`f64` reads every pair
(`work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`).
