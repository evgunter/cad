---
id: main-red-a-cylinder-wall-through-a-prism-corner-escalates-its-union-volume-at-1e-12
kind: issue
title: Main red: a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta's union fails VolumeUncomputable (Escalated) at ε 1e-12
status: open
opened: 2026-11-30
priority: P1
cost: M
---


Found by `tang/glued-locus-touch` (TANG) on PR 7936's `test (kernel)`, outside its fence.

`sweep/tests/a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta.rs`
`a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta` panics
at ε 1e-12, where it expects the union to build ("the union builds at
eps 1e-12"):

```
ResultInvalid { findings: NotFinished { findings: [VolumeUncomputable {
  solid: SolidKey(1v1), source: Face { face: FaceKey(15v3), source:
  Escalated { cause: Indeterminate { margin: MarginDiag(Value(2.813857544654365e-12, ..
```

Measured on bare `origin/main` at `ace1ffb9f` (a worktree of its own,
`CAD_TOLERANCE_EPS=1e-12`): the same panic, the same margin. So it is
main's, not the PR's. The test was restored by PR 7826
(`lathe/restore-merge-dropped-tests`), and it does not appear in the
2026-11-30 nightly's 1e-12 shard logs, so no nightly has named it.
Whether the 1e-12 row should build or refuse typed (the 1e-6 row
expects `Escalated { PierceCurvature }`) is the fix's question.
