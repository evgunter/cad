---
id: a-ball-beside-its-fillet-takes-the-fillets-count-on-every-column
kind: issue
title: a ball face joined to a fillet by a shared rim is laid at the fillet's column count, and the tour's die draws up to 1.27 times the triangles for it
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [9335]
---

Found re-blessing the viewer's display budget table (`crates/viewer/tests/display_budget.rs`, `ANSWERS`), which PR 9335 moved.

`[mesh.sizing]` divides a run "at the finest step anything in the run asks" (`crates/mesh/README.md`; `division::asked`). A die's pip is a ball face joined to the fillet round its edge, so the ball takes the fillet's count on every row of its lattice. On `die_composed` at δ 1e-3 the pip went from 23 columns to 50, the 50 its rim was already chorded at.

Counted at PR 9335's merge (`3bb4a9d8f`) and at its first parent, the same bodies face by face. Every face that moved is a pip:

| `die_composed_tour`, δ | triangles | the 29 ball faces |
|---|---|---|
| 5e-3 | 3,650 to 4,154 (1.14x) | 1.31x |
| 1e-3 | 12,414 to 14,934 (1.20x) | 1.40x |
| 1e-4 | 112,418 to 140,054 (1.25x) | 1.45x |
| 1.12e-5 | 954,578 to 1,211,450 (1.27x) | 1.47x |

So the growth does not fade as δ shrinks. PR 9335 put the cost at 0.55% over `mesh`'s test set, and its largest growth on one face at 4,604 to 5,424 (1.18x). One pip at δ 1e-4 goes from 2,338 to 3,654 (1.56x). No body like this was in that set.

What it costs a person: where the viewer's triangle budget binds, the tour's die is drawn at δ 1.39e-5 and not 1.12e-5, about a quarter coarser.

The rule is ratified, and it is right that the ball's columns meet the rim's points: 23 columns against 50 points is the misalignment that can fold. What is open is whether every row of the ball has to carry the finest count, or whether a face may thin its columns away from the rim. Nothing here says that is worth its cost.
