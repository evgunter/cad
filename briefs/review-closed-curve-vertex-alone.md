# EMBEDCORNER: review of the closed-curve-vertex-alone PR (dual review; you are one of two)

Branch `embedcorner/closed-curve-vertex-alone`. **Your dispatch names the frozen head and the PR
number.** The base is `embedcorner/lens-second-order` (PR 8188), or main once 8188 has landed.

- **Unit:** `work/embedcorner/a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner.md`.
  The row closes on the branch.
- **The other reviewer** reads the same head with this brief. You do not see each other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full. It is the second half of this review, and its
  output section is owed.
- The PR body: the record.
- The diff: `git diff $(git merge-base <base> <head>)...<head>`.
- The implementer brief: `briefs/closed-curve-vertex-alone.md` on `origin/embedcorner/briefs`.
- The measurements on `origin/embedcorner/closed-curve-vertex-alone-measure`.
- 8188's two reviews: `review/lens-second-order.md` on
  `origin/embedcorner/review-lens-second-order-a` and `-b`.
- `work/embedcorner/log.md`, the 2026-12-04 class entries: 8159, 8188, 8142 and 8189.

**Why dual.** This is a new corner reading. A wrong one certifies a self-intersection. Assume it
can be wrong in a way its rows do not see.

Falsify each claim below by execution where you can (constructed cells, probes, mutants). Mark
each HOLDS, FALSIFIED or UNSURE, with evidence.

1. **The join.** The closed curve is read through its own vertex only where it is G1 there, to
   the band.
   - Build a closed curve with a corner of one band at its join.
   - Build one whose join is G1 but whose curvature jumps.
   - Is either read wrongly?
2. **The closed form.** The curve is read over its whole closed span, not one arc. Find a cell
   where one arc's reading would decide differently.
3. **The seam line.** It is a wall beside the curve.
   - It must be read strictly off the curve by the wall test, over hull_of(R, cell).
   - Test a seam line touching the curve, and one ulp each side of it.
   - Test a seam line crossing the curve away from P.
4. **The touching face's corner at P.** Say what reads the pair after presentation: first order,
   or 8142's arm. Then check it.
   - Build a touching face whose corner sides part one band past the curve, and one just inside
     it.
   - Mirror it, reverse it, and swap A and B.
5. **Two keys at one point** (5v3, 6v3). Does the vertex-alone reading handle a cell that holds
   both?
6. **Guards and mutants.**
   - Each guard in the PR's table reds its row.
   - Run the mutants in pairs as well as singly.
   - Apply each mutant where the guard is used.
   - Any disclosed subsumption must be true by the pair mutant.
7. **Composition.**
   - The lens reading, `corner_of`'s other arms and the composed exit are unchanged.
   - If the sibling `embedcorner/two-shared-arcs` is up at dispatch, check that the two do not
     claim one cell differently. Do not block on it.
8. **Nothing certifies that should not.**
   - No `Crosses` body or pinned refusal moves to `Embedded`, across the suite's negatives and
     the tour's three benches.
   - Each move is explained by the reading.
   - Check the witnesses: the 8 asks and the 4 asks.
9. **CI on the frozen head.** Kernel must be red only on main's known reds:
   - the cone-legs row;
   - `offer_rows`;
   - `square_search` (intermittent);
   - the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
   - the timing bar;
   - the two P1 slow rows that have their own lanes.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-closed-curve-vertex-alone-<a|b>`, as your dispatch names it.
  Never merge it.
- Use the dev profile.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 120 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/closed-curve-vertex-alone.md` and push. Do not name your model.
