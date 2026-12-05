# PR 8331 — MAJOR 3, second ruling: the fold budget, sized by what the fold loop does near a pole; A filed

From the TESSLANE orchestrator, 2026-12-05, on your prototype report (A1, A2, A3 each fail the 72 cells; B measured).

## Ruled

1. **A is not built here.** A sphere-wide plane that is right at both poles needs the machinery the cone's development has, generalised to two poles. File it as its own row on TESSLANE's slate (the sphere arm triangulates in one affine image of its chart, and near a pole a triangle well-shaped there stands edge-on on the sphere), P2, cost H, with A1, A2 and A3's measurements, the mechanism as you measured it at the raising site, and every cell that still folds after this unit.
2. **The fold budget is raised, but not to a number fitted to two cells.** Your rounds read like a law: 12 at 1e-3, 18 at 1e-5, more than 20 at 1e-7, about three a decade, which is what a loop that halves its way toward the pole would do. Measure it and size the budget from it:
   - With the budget lifted (64, then 200 if any cell is still folding at 64), the rounds each of the 72 cells and the rod's cells take to mesh, and whether the 1e-7 cells mesh at all. If they do, the family is covered down to where `ThroughPole` answers, and the budget is the least power of two that covers that distance with the margin the present doc gives its own number (it measured three and took six).
   - Say what a round does there (where `inside_point` puts the point, and how the folded triangle's distance from the pole moves round to round), so the doc can state the law it rests on as measured, in a sentence, rather than a count of cells.
   - If the 1e-7 cells do not mesh at any budget, the budget covers 1e-3 and 1e-5 with that margin, and the 1e-7 cells stay pinned as folds on A's row.
3. **What the larger budget costs where a fold never clears.** Each round is a rebuild of the face. Over `mesh` whole and `sweep`'s meshing modules: every face that reaches the old budget of six today (the rows pinned `FoldedTriangle`, the 31 cells PR 7573 recorded as lost to the join's check, the six 1e-7 cells), its time to refuse at six and at the new budget, and its outcome at the new budget (still folds, or meshes: a pinned fold that now meshes is re-pinned as a mesh and checked closed, wound and within δ). If any face's time to refuse grows past a second or so, say so with the face; a loop that stops when a round makes no progress (the folded count does not fall and the fold does not move) is then the better stop, and I rule on it with your numbers.
4. **Rows.** One row holds the law: the beside-a-pole circle at 1e-3 and 1e-5 (and 1e-7 if it meshes) across the δ sweep, each cell meshing, closed, wound, within δ, with the rounds it took under a bound that goes red if the loop stops converging. The reviewer's row (the 1e-3 unions at δ 1e-1) is inside it. The rod at gap 1e-6, δ 1e-1 is pinned as a mesh.
5. **`MAX_FOLD_ROUNDS`' doc** is re-written for what it now rests on (present tense, the numbers in the PR body): its sentence that the beside-a-pole faces "refuse as they did" is no longer true. The "two budgets' sum and one" ceiling still reads true with the new number; check `crates/mesh/README.md`'s list of the lane's other constants, which names the correction's budget, and add or true this one's line there.
6. **The PR body says plainly** that this is a cover: the mechanism is the plane, the cure is A's row, and what this unit does is let the fold loop finish where it converges.

## The ε rows

Your plan is taken as you state it. Re-run the 1e-12 leg from a clean worktree. Three rows fail at 1e-6 at the fixture's boolean; where a row can be built without the boolean, build it so.

Then the fix list (`PR-8331-fix-list.md`), the merges, the pre-push list, one push. Tell me when the budget's measurement is in, in a short message: I do not need to rule again unless item 3 finds a slow refusal or the law does not hold.
