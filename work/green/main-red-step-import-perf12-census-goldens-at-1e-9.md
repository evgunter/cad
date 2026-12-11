---
id: main-red-step-import-perf12-census-goldens-at-1e-9
kind: issue
title: step-import's perf12_census_goldens is red at ε 1e-9 on a Debug-format change
status: open
opened: 2026-12-10
priority: P2
cost: E
---


The TOPO P0 lane on PR 8550 (`topo/glued-class-read`, head 4929905701) found this while running the slow-set rows that scan its touched files: `crates/step-import/tests/perf12_census_goldens.rs` (module of `crates/step-import/tests/all.rs:133`) is red at ε = 1e-9. The golden mismatch is a `Debug` change, `Result { cell: … }` → `Vertex(…)`, in a file PR 8550 does not touch. The lane found no row tracking it.

Not yet reproduced on a bare main build by the orchestrator; the first step is to run the row on origin/main at 1e-9 and either re-pin the golden (if the format change on main was intended) or close this as PR 8550's.
