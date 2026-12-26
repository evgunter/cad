---
id: lily-tess-budget-rows-want-a-re-cut
kind: issue
title: The lily's tess-budget rows want a re-cut: lily_leaf_b and _c are swept tori where the baseline holds NURBS faces, lily_arch is gone and lily_stem is one glued body
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Filed by DEMOS (`demos/lily`, 2026-12-26).

`docs/tess-budget-data/tess-budget-baseline.csv` holds the lily as it was before that branch. From the tour's own counts at each body's δ (no budget sweep was run):

| piece | baseline | now |
|---|---|---|
| `lily_stem` + `lily_arch` | 476 + 1472 triangles, 4 faces each | one `lily_stem`, 7 faces, 1952 triangles |
| `lily_leaf_b`, `lily_leaf_c` | 5254 triangles each, faces 2 and 3 NURBS | 212 each, faces 2 and 3 tori |

So the nightly's tess-budget gate (`tools/tess-lint`) should report, once the branch lands, `lily/lily_leaf_b` and `lily/lily_leaf_c` as "a different face: chart nurbs -> torus" and `lily/lily_arch` as vanished. That is read from the lint's rules, and not seen.

## Owed

Re-cut the baseline (`docs/TESS-BUDGET.md`, "Re-cutting the baseline"), and take the two leaves out of the sized scenes that `tools/tess-lint/tests/baseline_census.rs` lists. `the-teapot-vessels-tess-budget-rows-want-a-re-cut-at-its-sphere-face` wants the same sweep.
