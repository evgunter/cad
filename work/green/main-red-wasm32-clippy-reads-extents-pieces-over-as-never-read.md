---
id: main-red-wasm32-clippy-reads-extents-pieces-over-as-never-read
kind: issue
title: main red: the viewer job's wasm32 clippy fails on geom-brep extent.rs's Pieces { over } as a field never read
status: open
opened: 2026-12-06
priority: P1
cost: E
---


Found on PR 8508 (a one-comment pncad probe), run 47623967860, job
`viewer app feature (eframe + wgpu, wasm32)`, step `wasm32 clippy (the
browser entry point)`, on main's tree merged with nothing that touches
geom-brep:

    error: field `over` is never read
      --> crates/geom-brep/src/extent.rs:2179:9   (`Pieces { over: (T, T), .. }`)

The native lint is green, so the field is read only under a cfg the
wasm32 target compiles out. Every PR whose seeds turn the viewer job on
(viewer, pncad, bvh) goes red on it. The newest commit touching the file
is `f933e28f49` (2026-12-06, spline-locus); not bisected.

Done when the wasm32 clippy step is green on main.
