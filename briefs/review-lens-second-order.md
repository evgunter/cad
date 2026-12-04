# EMBEDCORNER: review of the lens-second-order PR (dual review; you are one of two)

Branch `embedcorner/lens-second-order`. **The frozen head and the PR number are named in your
dispatch.** Its base is `embedcorner/second-order-arm` (PR 8142), or main once 8142 lands.

- **Unit:** `work/embedcorner/a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner.md`.
  The row closes on the branch.
- **The other reviewer** reads the same head with this brief. You do not see each other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md` in full. It is the second half of this review, and its
  output section is owed.
- The PR body, which is the record.
- The diff, `git diff $(git merge-base <base> <head>)...<head>`.
- The implementer brief, `briefs/lens-second-order.md` on `origin/embedcorner/briefs`, with the
  spike's five pitfalls from `briefs/second-order-arm.md`.
- The measurements on `origin/embedcorner/lens-second-order-measure`.
- 8142's reviews:
  - `review/second-order-arm.md` on `origin/embedcorner/review-second-order-arm-a` and `-b`;
  - `review/second-order-arm-delta.md` on `origin/embedcorner/review-second-order-arm-delta`.
  Together they cover the arm this reading extends, and the composed exit's unreachability.

**Why this is a dual review.** This is a second-order reading at a corner no reading reached.
A wrong one certifies a self-intersection. Every corner-reading dual review this sitting found a
MAJOR or a wrongly disclosed guard. Assume this one can be wrong in a way its rows do not see.

Falsify each claim below by execution where you can (constructed cells, probes, mutants). Mark
each HOLDS, FALSIFIED or UNSURE, with evidence.

1. **Taylor's argument holds at each end.**
   - Is `H″ = b_O″ − g″·a_O′² − g′·a_O″` the second derivative of the other edge's height over
     the read curve's graph?
   - Is it enclosed over the leaving piece and decided toward the face?
   - Is it levered at the tie's arm, not the cell's?
   - Check the concession, that what goes unread lies within the band, at an arm whose sagitta
     only just clears K·ε.
2. **The middle.** The PR either argues that both ends cover the lens's interior, or reads the
   interior as a first-order pair.
   - Build a lens whose two edges cross between the ends: an S-shaped other edge, tangent at
     both ends.
   - Build one whose interior gap closes to within the band away from both ends.
   - Is either read wrongly?
3. **Pitfall 2, the leaving piece.**
   - Construct a rim whose parameter hull over the cell encloses `|C′|²` to zero. Each end's
     piece must still be taken alone.
   - Construct a lens whose two vertices are a fraction of a band apart. Do the two pieces
     overlap or leave a gap?
4. **Pitfall 5, direction from the fact.**
   - Mirror each witness, reverse its orientation, and swap which face is A. The verdict must
     not change.
   - Build a lens whose two ends part opposite ways. It must refuse, or certify only by the true
     sign at each end.
5. **The near misses.** Curvatures one band apart, both ways, at each witness shape. A pair
   that truly crosses must never certify.
6. **Guards and mutants.**
   - Each guard in the PR's table reds its row.
   - Run the guard mutants in pairs as well as singly. 8159's two walk-domain guards each
     covered the other, and the disclosure beside them named the wrong cover.
   - Any subsumption disclosed beside a guard must be true. Check it by the pair mutant, not by
     reading the stated reason.
   - Add a mutant that reads one end only, and one that encloses the hull.
7. **Composition.**
   - The reading sits among `first_order`'s separators, before 8142's composed exit.
   - The exit's shape is unchanged.
   - Is the exit still unreachable from tier 3 (8142's MINOR-1)? If this reading lets a tie
     reach it, the disclosure beside it is now false.
8. **Nothing certifies that should not.**
   - No `Crosses` body or pinned refusal moves to `Embedded`, across the suite's negatives and
     the tour's three benches.
   - Each move is explained by the lens reading.
   - Check the witnesses: the two `a_plane_touching_a_bore_rim…` rows, and the bore-rim lens's
     1536–1815 splits per pose.
9. **CI on the frozen head.** Kernel must be red only on main's known reds:
   - the cone-legs row;
   - `recourse_roster`;
   - `offer_rows`;
   - `square_search` (intermittent);
   - the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
   - the timing bar on `a_cylinder_resting_on_a_box_top…`;
   - `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`, if 8142's lane has filed it.

   Show any other red on main, or attribute it to this PR.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-lens-second-order-<a|b>`, as your dispatch names it. Never
  merge it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 120 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit the report as `review/lens-second-order.md` and push. Do not name your model.
