---
id: a-turned-fillet-that-misses-its-taper-reports-an-infinite-distance
kind: issue
title: An imported turned fillet that misses its taper by a hair is refused at an infinite distance, or one thousands of times the error
status: open
opened: 2026-12-24
---


Our own export of a filleted taper, with the fillet's tube radius moved in
the text, at ε 1e-9 (`a_fillet_that_misses_its_taper_by_a_hair_refuses_typed`
in `crates/step-import/tests/a_turned_blend_beside_a_cone_or_another_blend_imports_as_built.rs`
pins the kind and not the distance):

- 3e-8 m too large, the cone and torus cross, and the refusal reported a
  miss of 1.3e-4 m.
- 3e-8 m too small, they stand apart, there is no section to measure to, and
  the miss was `inf`, which the message puts down to numbers "too large, or
  too degenerate, to measure".

Measured in PR 10471 before it merged the fix of
`an-edge-refusal-reports-a-distance-that-follows-the-band`, and not since.

Done when the refusal states how far the two surfaces are from tangent.
