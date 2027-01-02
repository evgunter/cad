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

## Five more tour bodies grew with the die (2027-01-02, DEMOS, PR 12497)

The nightly's tess-budget gate is red on six bodies whose shape did not
change: the die, and the five below. Triangles at the tour's own δ:

| body | committed baseline | before PR 9335 | main | what grew, baseline to main (two halves summed) |
|---|---|---|---|---|
| `diecomposed` | 3650 | 3650 | 4154 (1.14x) | each pip's ball, 66 to 90 |
| `lily/lily_lantern` | 1900 | 1860 | 2692 (1.42x) | the ball 1562 to 2336, the cones 96 to 94 and 62 to 86 |
| `snowman/snowman_rolled` | 2368 | 2338 | 2728 (1.15x) | the balls 1244 to 1364 and 684 to 924; the fillet stays 440 |
| `snowman/snowman_union` | 2064 | 2030 | 2184 (1.06x) | the balls 1320 to 1287 and 744 to 897 |
| `snowman/snowman_bitten` | 1552 | 1510 | 1638 (1.06x) | the large ball 1320 to 1287, the bite 232 to 351 |
| `teapot/teapotlid` | 2500 | 2486 | 2640 (1.06x) | the ball 682 to 812; the three tori stay 1516 |

"Before" is a sweep at the merge's first parent (`256183aaf2`), but for the
lid's, which is the nightly of 2026-12-13 (main `f44fabb512`): the sweep at
the parent was stopped before it reached the teapot. The nightly of 12-16 is
the first to read main's numbers, and no code of `crates/mesh/src` or of the
tour changed between the merge and it. So PR 9335 is measured as the cause
of the first five, and inferred for the lid. The snowmen's two balls have no
fillet between them in the union and the bite: two balls of unlike radius on
one rim pay as a ball and its fillet do.

**The baseline is not re-cut on these six**, and the gate stays red on them,
until one of two things: a face may thin its columns away from a shared rim
and the counts come back, or this track says that the growth is what the
approved rule costs, and the rows are re-cut with that reason
(`docs/TESS-BUDGET.md`, "Re-cutting the baseline"). One scene goes with the
second: `teapot/teapotvessel`'s two tori went from 432 to 478 triangles each
with no change of shape, and are in the baseline already, since that
scene's faces had to be re-keyed.
