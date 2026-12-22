---
id: main-red-the-tess-lint-baseline-census-pins-the-triangle-count-before-the-teapot-re-cut
kind: issue
title: Main red: tools/tess-lint baseline_census the_committed_baseline_sizes_this_much pins 428290 triangles, which PR 7780's re-cut baseline (teapot handle, lily leaf) moved to 427802
status: closed
opened: 2026-11-25
priority: P1
cost: E
refs: [7780, 7755]
closed: 2026-12-02
pr: 8086
---

Filed by INSIDE's orchestrator (2026-11-25) from PR 7755's CI. The
`tools` job went red on its merge ref after main moved, and was green one
push earlier.

`tools/tess-lint/tests/baseline_census.rs`
`the_committed_baseline_sizes_this_much` asserts `t.triangles ==
428_290`. PR 7780 (`49f4da5b86`, "the teapot's re-cut handle and the
lily's mirrored leaf in the tess-budget baseline") changed
`docs/tess-budget-data/tess-budget-baseline.csv`, and the sweep now reads
427802. The literal was not moved with it. The test's other literals
(`nurbs_triangles` and the rest) were not checked: a hosted run
stops at the first failed assertion.

The fix re-takes every literal in the test from the committed baseline
(`memories/output-stability-as-justification.md`: the number reports
what the baseline holds; it is not a target to preserve), in a PR
whose diff edits the test so the `tools` row runs. Every PR whose
merge ref includes PR 7780 sees the red until then.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Re-cut, not held. Every literal in `the_committed_baseline_sizes_this_much`
was re-taken from the committed baseline, folded as `SceneTotals::add`
folds it. The same fold over the pre-7780 baseline gives back the old
literals exactly.

| literal | was | now |
|---|---|---|
| `triangles` | 428,290 | 427,802 |
| `nurbs_triangles` | 358,574 | 358,862 |
| `grid_cells` | 164,574 | 164,695 |
| `patch_cells` | 151,470 | 151,699 |
| `opt_cells` | 140,675 | 140,886 |
| `span_opt_cells` | 150,020 | 150,020 |
| held span gain | 0.9204 | 0.9211 |
| recoverable | 1.0970 | 1.0978 |

The move is PR 7780's deliberate re-cut (the teapot's handle and the
lily's leaf). INSTR's duplicate,
`work/instr/main-red-the-baseline-census-sums-427802-triangles-against-its-pin-of-428290`,
closes with this PR.
