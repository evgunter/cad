---
id: a-very-narrow-thread-step-takes-minutes-to-refuse
kind: issue
title: A thread with a step under a micrometre takes minutes to refuse to mesh
status: open
opened: 2026-12-27
priority: P3
cost: M
---

A step 0.3 µm deep took 173 to 200 s before `mesh::tessellate` refused it. On
its fit's chart a step 1 µm deep (another case) took 24 to 27 s, so slow
refusals are older than the leaning chart (`crates/mesh/src/nurbs_cert.rs`,
`Lean`). A viewer that tries it is stuck meanwhile.

Where the time goes was not measured. The likely places are the rounds of
`crates/mesh/src/correction.rs` and of the pinch splits, each of which
triangulates the face again, on a narrow wall's many cells.

A δ that no lattice can meet, no more than twice what a wall's fit is off its
screw, is refused at once (`crates/mesh/src/chords.rs`, `FaceLattice::of`). Just
above that the work is long as well: a 500 mm coil of stray 6.7e-9 m took 69 s
at 2.5 strays, and gave no answer in 15 minutes at 2.2. The lattice is sized at
half of δ without the charge, so its first guess is too coarse there and the
correction does the rest.

Found by the review of PR 11924. The probes are on
`newverbs/review-thread-mesh-kqwzdp-probes`.
