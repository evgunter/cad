---
id: tesslane
kind: program
title: TESSLANE — the tessellator: which faces it meshes, how coarsely and how fast, and what certifies the result
status: active
opened: 2026-11-14
group: kernel/mesh
prefix: tesslane/
tag: (TESSLANE orchestrator)
paths: [crates/mesh/*]
keep_out: [successor of TESS and TESSSIZE which merged here on 2026-11-14 (docs/doc-ledger/tess-and-tesssize-leave-the-tracker.md), and of CHORD and TESSLIE which merged here on 2026-12-26 (docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md), a C0 crease inside a face is being retired at its source by Ev's ruling on PR 5913 (DESIGN [topology]) so no row here generalises a crease arm, props/quad/ and patch_bound.rs and certify.rs are other programs' (ENCL holds patch_bound.rs), the tess-budget document and tools/tess-meter are INSTR's, demos/tour pins are re-pinned in the moving PR with what moved and why, the guide page docs/guide/meshing.md is LIB's, D9's byte-identical replay is ratified ground - a mesh byte that moves is re-baselined with the cause named and never weighed against the change]
---

Everything in `crates/mesh` is one track. Its rows ask four questions:

- **Reach**: a face that builds, passes the tiers and measures, but that
  no lane meshes.
- **Sizing and speed**: how dense a lane's mesh is, the theorem that says
  it is enough (`crates/mesh/README.md`, `[mesh.sizing]`), and how long a
  person waits for it.
- **Honesty**: a body that the mesh gets wrong and answers `Ok`, or
  panics on, and a refusal whose words name the wrong cause.
- **Arithmetic**: what a count is computed from, and what certifies it.

They read the same lattice and chord code, and a new arm of a lane owes
its sizing theorem in the same change.

Slate and posture: `work/tesslane/plan.md`; narrative in
`work/tesslane/log.md`.
