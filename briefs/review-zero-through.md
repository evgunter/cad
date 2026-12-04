# EMBEDCORNER: review of the zero-through PR (dual review; you are one of two)

Branch `embedcorner/zero-through`. **The frozen head and the PR number are named in your
dispatch.** The base is main.

- **Unit:** `work/embedcorner/a-vertex-shared-alone-presented-through-the-vertex-is-not-read-at-second-order.md`.
  The row closes on the branch.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's
  work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full. It is the second half of this review, and
  its output section is owed.
- The PR body: the record.
- The diff: `git diff $(git merge-base origin/main <head>)...<head>`.
- The implementer brief: `briefs/zero-through.md` on `origin/embedcorner/briefs`.
- The spike's five pitfalls, in `briefs/second-order-arm.md`.
- The measurements on `origin/embedcorner/zero-through-measure`.
- PR 8142's three reviews. They cover the arm this extends.
  - `review/second-order-arm.md` on `origin/embedcorner/review-second-order-arm-a` and `-b`.
  - `review/second-order-arm-delta.md` on `origin/embedcorner/review-second-order-arm-delta`.

**Why dual.** This is a new presentation for E7's second-order certificate. A wrong reading
certifies a self-intersection. Every corner-reading dual review this sitting found a MAJOR or
a wrongly disclosed guard.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants).
Mark each HOLDS, FALSIFIED or UNSURE, with evidence.

1. **Taylor's argument holds on each half of the through-side.** Check that:
   - the vertex lies on the separator to the band;
   - the first-order rate is zero to the band, as tier 3 decided;
   - the second derivative is enclosed over each half's piece and decided one strict sign
     toward the face;
   - the lever is the tie's arm.

   Then check the concession, at an arm whose sagitta only just clears K·ε.
2. **Both halves.** The two halves of a through-side can part opposite ways. Build:
   - an S-shaped side through the vertex: an inflection at the vertex, a line on one side and
     a curve on the other;
   - a circle edge through the vertex against a line through it;
   - a side that parts on one half and is in-band on the other.

   Is any of them read wrongly?
3. **No hull across the vertex.** An enclosure spanning both halves sees a sign change at the
   vertex. Find a cell where the hull would decide and the true halves disagree. Check that
   the code takes each half alone.
4. **Pitfall 5: direction from the fact.**
   - Mirror each witness, reverse its orientation, and swap which face is A. The verdict must
     not change.
   - Check `Tier3Facts::moved` on a through-side tie.
5. **Pitfalls 3 and 4.** An undecided or unbounded enclosure on either half splits. No in-band
   reading comes from a cell's lower bound.
6. **Guards and mutants.**
   - Each guard in the PR's table reds its row.
   - Run the guards in pairs as well as singly (8159's pair-covering guards).
   - Any subsumption disclosed beside a guard is true by the pair mutant.
   - Add two mutants of your own: one that reads one half only, and one that encloses the
     hull across the vertex.
7. **Composition.**
   - 8142's composed exit keeps its shape and its unreachability.
   - If the reading lets a tie reach the exit, the disclosure beside it is false.
   - Check the composition with the lens lane (`embedcorner/lens-second-order`), as it stands
     at dispatch. Do not block on it.
8. **Nothing certifies that should not.**
   - No `Crosses` body or pinned refusal moves to `Embedded`, across the suite's negatives and
     the tour's three benches.
   - Each move is explained by the through-side reading.
   - Check the witness: the boss over a hole by pose, its pairs at `8v1`, `11v1` and `5v1`,
     and how many of its 56 refusals move.
9. **CI on the frozen head.** Kernel must be red only on main's known reds:
   - the cone-legs row;
   - `offer_rows`;
   - `square_search` (intermittent);
   - the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
   - the timing bar on `a_cylinder_resting_on_a_box_top…`;
   - `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`, until arc-overlap-tie
     lands.

   Show any other red on main, or attribute it here.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-zero-through-<a|b>`, as your dispatch names it. Never merge
  it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any
  job over 600 s `setsid`-detached, and poll it in the foreground.

**Report**, in at most 120 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/zero-through.md` and push. Do not name your model.
