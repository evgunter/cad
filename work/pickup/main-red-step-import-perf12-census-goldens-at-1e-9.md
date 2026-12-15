---
id: main-red-step-import-perf12-census-goldens-at-1e-9
kind: issue
title: step-import's perf12_census_goldens is red at ε 1e-9 on a Debug-format change
status: closed
opened: 2026-12-10
priority: P2
cost: E
closed: 2026-12-15
---


The TOPO P0 lane on PR 8550 (`topo/glued-class-read`, head 4929905701) found this while running the slow-set rows that scan its touched files: `crates/step-import/tests/perf12_census_goldens.rs` (module of `crates/step-import/tests/all.rs:133`) is red at ε = 1e-9. The golden mismatch is a `Debug` change, `Result { cell: … }` → `Vertex(…)`, in a file PR 8550 does not touch. The lane found no row tracking it.

Not yet reproduced on a bare main build by the orchestrator; the first step is to run the row on origin/main at 1e-9 and either re-pin the golden (if the format change on main was intended) or close this as PR 8550's.

## Closed

Reproduced on main ed8829da5 by a hosted probe at ε 1e-9 (run 49487138890), and locally. The drift is one `record` line in each of the three goldens (1e-6, 1e-9 and 1e-12, not only 1e-9). The `Debug` of a coincidence record's `cells` lost its `Result { cell: … }` wrapper with `b91f978865b` (2026-12-07, "an operation's rows admit no result cell"), an intended type change. Each line is otherwise identical: relation, site, margin and discharge are unchanged. So the verdicts did not move, and the goldens were re-blessed (branch `pickup/tracker-1215`). The row passes at all three ε.
