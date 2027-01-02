---
id: a-turned-fillet-that-misses-its-taper-reports-an-infinite-distance
kind: issue
title: An imported turned fillet that misses its taper by a hair is refused at an infinite distance, or one thousands of times the error
status: open
opened: 2026-12-24
---


Our own export of a filleted taper, with the fillet's tube radius moved in
the text by 1e-6 m, at ε 1e-9
(`a_fillet_that_misses_its_taper_by_a_hair_refuses_typed` in
`crates/step-import/tests/a_turned_blend_beside_a_cone_or_another_blend_imports_as_built.rs`
pins the kind and not the distance), refuses `EvidenceMiss`:

- Too large, the cone and torus cross, and the miss is 7.7e-4 m, the
  distance along the wall to the crossing.
- Too small, they stand apart, there is no section to measure to, and the
  miss is `inf`.

Moved by 3e-9 m, in the band, it refuses `SectionInBand` at 3.0e-9 m, which
is the error.

Done when the refusal past the band also states how far the two surfaces are
from tangent.
