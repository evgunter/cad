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
