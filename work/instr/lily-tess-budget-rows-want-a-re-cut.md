---
id: lily-tess-budget-rows-want-a-re-cut
kind: issue
title: The lily's tess-budget rows want a re-cut: lily_leaf_b and _c are swept tori where the baseline holds NURBS faces, lily_arch is gone and lily_stem is one glued body
status: closed
opened: 2026-12-26
priority: P2
cost: E
closed: 2027-01-02
pr: 12497
---

Filed by DEMOS (PR 11511, 2026-12-26). `docs/tess-budget-data/tess-budget-baseline.csv` (cut 2026-11-10) holds the lily as it was before that PR.

**The nightly's tess-budget gate is red already, on the lily among others**: run 51902506956 (2026-12-26, before the PR) has 7 findings, `lily/lily_lantern` 1900 -> 2692 triangles (1.42x) one of them. They are on `work/green/main-red-k-lint-release-budget-finds-diecomposed-triangles-up-1-14x.md`, which has traced only the first. This row is what PR 11511 adds.

| scene | baseline | after the PR | expected in the gate |
|---|---|---|---|
| `lily/lily_stem` | 476 triangles, 4 faces | 1952, 7 faces | **triangles 4.10x**: the body is now both tubes |
| `lily/lily_arch` | 1472 triangles, 4 faces | gone | vanished |
| `lily/lily_leaf_b`, `lily/lily_leaf_c` | 5254 triangles each, faces 2 and 3 NURBS | 732 each, faces 2 and 3 tori | a different face, chart nurbs -> torus |

The stem's growth is no growth of the plant's: the two tubes were 476 + 1472 = 1948 triangles as two bodies. The triangle counts are measured, at each piece's own deviation. The last column is read from the lint's rules and from what it printed for other bodies, and was not seen.

## Owed

Re-cut the baseline (`docs/TESS-BUDGET.md`, "Re-cutting the baseline"). `the-teapot-vessels-tess-budget-rows-want-a-re-cut-at-its-sphere-face` wants the same sweep.

`tools/tess-lint/tests/baseline_census.rs` pins the committed baseline, so the re-cut moves it. By this PR's part alone, computed from the committed CSV and not run:

| census | now | this PR's part |
|---|---|---|
| rows | 1785 | -1 (stem +3, arch -4) |
| sized rows | 72 | -4 |
| scenes in the baseline | 85 | -1 |
| scenes carrying a sized face, and the roster of scenes that gate a re-key | 17 | -2 (`lily/lily_leaf_b`, `lily/lily_leaf_c`) |
| indistinguishable pairs across every row | 27,603 | +7 (stem 2 to 9, arch 2 to none, each leaf 1 to 2) |
| scenes carrying such a pair | 85 | -1 |
| triangles | 389,018 | -9,040 |
| triangles on sized faces | 267,262 | -10,400 |
| `grid_cells` / `patch_cells` / `opt_cells` / `span_opt_cells` | 126,477 / 117,667 / 107,126 / 112,508 | -5,426 / -1,948 / -1,864 / -6,144 |

The two ratios that the last line gives move with it. The pairs among the sized rows (7) and the rows at the split bound (9) have no short leaf in them, so this PR does not move them. The tables of `docs/TESS-BUDGET.md` name both leaves (:472, :473).

## Closed (2027-01-02, PR 12497)

Re-cut from a sweep of main `b5d6abb9d5`. The stem reads 1952 triangles on
7 faces and each short leaf 732 on tori, as the table above says;
`lily/lily_arch`'s rows are gone. The same re-cut takes the three buds
(230 to 242), whose bellies became spheroids in PR 11790. `lily/lily_lantern`
is not re-cut: its shape did not change
(`work/tesslane/a-ball-beside-its-fillet-takes-the-fillets-count-on-every-column`).
