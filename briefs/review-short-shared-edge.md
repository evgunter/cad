# EMBEDCORNER: review of PR 8126, short-shared-edge (dual review; you are one of two)

PR 8126, branch `embedcorner/short-shared-edge`, **frozen head named in your dispatch**,
base main.

- **Unit:** `work/embedcorner/a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading.md`.
  The row closes on the branch.
- **The other reviewer** reads the same head with this brief. You do not see each other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md` in full. It is the second half of this review, and
  its output section is owed.
- The PR body: the record.
- The diff, `git diff $(git merge-base origin/main <head>)...<head>`.
- The measurements on `origin/embedcorner/short-shared-edge-measure`
  (`measure/short-shared-edge.md`).
- For the class: PR 8062's review history.
  - `review/short-other-edge.md` on `origin/embedcorner/review-short-other-edge-a` and `-b`.
  - `review/short-other-edge-delta*.md` on `origin/embedcorner/review-short-other-edge-delta`.
  - Its dual review and both deltas each found a guard that no row could red.
- PR 8128's reviews: `review/wall-strict*.md` on `origin/embedcorner/review-wall-strict`.
  That PR found the far-bound and cell-only wall-test holes this PR must not repeat.

**Why this is a dual review.** `far_corner`, in `present_line_corner` and
`present_plane_corner`, now admits the read edge's own far end V′, its other edge O′ and that
edge's far end F′ into reach. R is widened to hold V′. A vertex let in wrongly certifies a
crossing. Assume it can be wrong in a way its rows do not see.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants),
and mark it HOLDS, FALSIFIED or UNSURE with evidence.

1. **The admission is exactly {E, O, O′, V, F, V′, F′}.**
   - A lone vertex in the cell, and a vertex of a wall other than F or F′, each still refuse.
   - Try:
     - a closed E (M7 says it is unreachable; check `corner_of`);
     - an E whose two ends share one other edge (O = O′);
     - an F′ that is V, or F;
     - a second edge at V′ (M6 survives, "defended by the strict wall test"; build the cell
       where that defence is all that stands);
     - V′ a vertex of more than two edges of the face.
2. **`leaves_line` from both ends** holds over all of the widened R, for each of O and O′:
   - one leaving tangent to the line;
   - one dipping across between pieces;
   - copies a turn away on a periodic chart;
   - `Interval` rounding at the decision.
3. **The wall test is strict past the line's NEAR bound, over hull(R widened, cell).** It
   reads through `wall_past`, which PR 8128 added.
   - Try a bracketed line (Interval, not a point).
   - Try an R that pokes out of the cell past V′.
   - Try a wall touching the line's continuation beyond V′.
   - Try a wall on the line between V and V′ that is not E.
   - Run a one-ulp mutant on each side.
4. **The connectivity argument holds from both ends,** for both corners. With D convex and
   both continuations empty, the face near each end is the wedge between E and that end's
   edge.
   - Construct a cell where O and O′ leave on opposite sides of E. Does the argument assume
     the same side?
   - Construct a cell where E is short and O′ turns back across E's continuation inside R.
5. **The mutants reproduce** (M1L/P to M5L/P red; M6 and M7 surviving), and the defences
   given for M6 and M7 are true. Also run a mutant that admits V′ for every corner, not
   only a short E.
6. **Nothing certifies that should not.** No `Crosses` body or pinned refusal moves to
   `Embedded` (the suite's negatives, the tour's three benches). Check:
   - the window and winding moves;
   - the oblique cut's split drop (86 → 69/70, cornered 14 → 10);
   - the re-asserted sphere-triangle row (now read by the equator from both ends).
   Each must be explained by the new admission.
7. **The rows filed carry the residue truly:** the new P0
   `a-coordinate-line-corner-of-two-lines-whose-other-is-short-is-read-by-no-corner-reading`,
   and the sweep's out-of-scope `present_walls` (a curved read edge).
8. **CI on the frozen head.** Kernel must be red only on:
   - the cone-legs row (`work/green/`);
   - the two inherited slow-set rows, routed to EMBEDCONE and EMBEDCHART:
     `a_cone_cut_out_through_its_base_…` and `a_nodes_corners_hold_and_its_lens_refuses`.

   Verify that those two are red on main without this PR's change. The lane says it checked
   with `far_corner` disabled.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-short-shared-edge-<a|b>`, as your dispatch names it.
  Never merge it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any
  job over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 120 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit the report as `review/short-shared-edge.md` and push. Do not name your model.
