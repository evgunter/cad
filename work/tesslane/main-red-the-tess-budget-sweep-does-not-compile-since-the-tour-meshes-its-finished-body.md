---
id: main-red-the-tess-budget-sweep-does-not-compile-since-the-tour-meshes-its-finished-body
kind: issue
title: Since 71c34e6a4c the tess-budget sweep does not compile: tessbudget.rs passes sb.body where tessellate takes an at-rest body
status: closed
opened: 2026-12-15
priority: P1
cost: E
closed: 2026-12-15
---


Found by LATHE's klein re-cut lane (PR 9347).

## Measured

`scripts/tess_budget_sweep.sh` builds `demo-tour --features budget` and
fails with E0308 at `demos/tour/src/tessbudget.rs:115`:
`pncad::mesh::tessellate(&sb.body, delta, tol)` passes a `Body`, where
`tessellate` now takes `&AtRestBody<f64>`. The nightly
`k-lint (release-budget)` row has failed at that compile since
71c34e6a4c (TESSLIE's `tesslie/finished-body`, 2026-12-13), e.g. job
152296567283 on run 49471364971. So the tessellation-budget gate does
not run at all; the PR gate never builds the `budget` feature.

## Owed

Mesh the finished body in the budget sweep as `run_body` now does, and
read `tess_meter::face_rows` off the same body. The first sweep that
compiles may move rows in every scene (the tour now meshes the finished
body): read each move under `docs/TESS-BUDGET.md`'s recourses before
re-cutting. The nightly step's one pin is then
`teapot/teapotvessel face 0` (INSTR).

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
