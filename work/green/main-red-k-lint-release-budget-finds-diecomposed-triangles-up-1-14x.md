---
id: main-red-k-lint-release-budget-finds-diecomposed-triangles-up-1-14x
kind: issue
title: Main red (nightly k-lint release-budget): an unpinned finding, diecomposed triangles 3650 to 4154 (1.14x)
status: open
opened: 2026-12-18
priority: P2
cost: E
---


Found by the GREEN orchestrator reading nightly run 50231795263 (main 3482a6daae, 2026-12-18), job `k-lint (release-budget)` (154923965725). The tess-budget gate's step in `.github/workflows/nightly.yml:472` passes only when its findings are the pinned list there (`:473`, one teapot face). It went red on a new one:

```
a finding other than the pinned ones:   FINDING diecomposed/diecomposed: triangles 3650 -> 4154 (1.14x)
```

The 12-17 nightly's same job was red too; whether on this finding has not been read. Next: bisect the triangle count's move (tess-lint on diecomposed), then re-bless with the reason (pin the finding beside the teapot's) or file the fix row on the program whose merge moved it.

## Traced (2026-12-23)

**This is PR 9335's merge** (`3bb4a9d8f`, the one division of the turn). `die_composed_tour`, the corpus's copy of this body, meshes at δ 5e-3 to 3,650 triangles at that merge's first parent and to 4,154 at the merge. All of it is on the pips' ball faces, which now take their fillets' column count (`a-ball-beside-its-fillet-takes-the-fillets-count-on-every-column`). Ev approved the rule on PR 9335, so the baseline is what is out of date. It is not re-blessed yet.

The same job also prints findings on `lily_lantern` (1.42x), three `snowman` bodies and `teapotlid`. They were not traced.

## Every finding of 2026-12-29

From a sweep of a branch cut from main of 2026-12-29 (LOFTMATCH, PR 12147),
built at `ci-tour` and with its own scene's rows folded in, 17 findings.
Beside `diecomposed`: `lily_stem` 4.10x, `lily_lantern` 1.42x, the three buds
1.05x, `lily_arch` gone, a face of each of `lily_leaf_b` and `lily_leaf_c`
another chart, `snowman_rolled` 1.15x, `snowman_union` and `snowman_bitten`
1.06x, `teapotlid` 1.06x, `impeller6` 1.45x, `impeller8` 1.51x,
`impeller12` 1.43x, and the pinned teapot face, whose text is now
`v0 0.0 -> 0.3551707453155754` and no longer the pin's `chart nurbs ->
sphere`. The lily's and the teapot's have rows on INSTR
(`lily-tess-budget-rows-want-a-re-cut`,
`the-teapot-vessels-tess-budget-rows-want-a-re-cut-at-its-sphere-face`).

## Six are left (2027-01-02, DEMOS, PR 12497)

PR 12497 traced every finding and re-cut the scenes whose shape or faces
changed: the impellers, the lily's stem, leaves and buds, the joined teapot
(its pin is gone from the nightly, so the step is a plain gate), and the
screw's spring, which main gained as an 18th finding with PR 11924. The gate
then fails on six: `diecomposed`, `lily_lantern`, the three `snowman` bodies
and `teapotlid`. All six are one cause, PR 9335's division of the turn, on a
shape that did not change, so they were not re-cut. The table and the
choice are TESSLANE's:
`work/tesslane/a-ball-beside-its-fillet-takes-the-fillets-count-on-every-column`.
This row closes with the last of them.
