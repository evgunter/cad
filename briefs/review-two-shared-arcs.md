# EMBEDCORNER: review of the two-shared-arcs PR (dual review; you are one of two)

Branch `embedcorner/two-shared-arcs`. **The frozen head and PR number are named in your
dispatch.** Its base is `embedcorner/lens-second-order` (PR 8188), or main once 8188 has
landed.

- **Unit:** `work/embedcorner/two-faces-sharing-both-arcs-of-a-conic-through-a-touch-vertex-refuse-structural-at-once.md`.
  The row closes on the branch.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's
  work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full. It is the second half of this review, and its
  output section is owed.
- The PR body, which is the record.
- The diff: `git diff $(git merge-base <base> <head>)...<head>`.
- The implementer brief, `briefs/two-shared-arcs.md` on `origin/embedcorner/briefs`.
- The measurements, on `origin/embedcorner/two-shared-arcs-measure`.
- 8188's two reviews: `review/lens-second-order.md` on
  `origin/embedcorner/review-lens-second-order-a` and `-b`.
- `work/embedcorner/log.md`, the 2026-12-04 class entries:
  - guards that cover for each other (8159);
  - a guard credited to a row that receives its value as a parameter (8188);
  - an exit no body reaches (8142);
  - a relaxed refusal reopening a hole (8189).

**Why dual.** This is a new corner reading. A wrong one certifies a self-intersection. Assume it
can be wrong in a way its rows do not see.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants). Mark
each HOLDS, FALSIFIED or UNSURE, with evidence.

1. **One curve.** The two shared arcs are read as one conic only where they join G1 to the band
   at both P and S′.
   - Build arcs of two conics one band apart at a join.
   - Build a join that is G1 at P and not at S′.
   - Is either read?
2. **Each face's side.** The two faces lie on opposite sides of the shared conic, and that side
   comes from the loop orders, not the cell.
   - Build a pair whose two faces lie on the same side: the wrong side. It must not certify.
   - Mirror it, reverse it, and swap A and B.
3. **The whole span.** The conic is read over its whole centred span. Find a cell where reading
   one arc's span alone would decide differently.
4. **Two keys at one point** (5v3, 6v3). Does anything read a cell holding both wrongly? Do
   `one_shared_vertex`, `vertex_alone`, `tied_apart` and `graph_of` still skip it, and is that
   right?
5. **Guards and mutants.**
   - Each guard in the PR's table reds its row.
   - Run the mutants in pairs as well as singly.
   - Apply each mutant where its guard is used, not in a pure core.
   - Any disclosed subsumption must be true by the pair mutant.
6. **Composition.**
   - The lens reading and the composed exit are unchanged.
   - If the sibling `embedcorner/closed-curve-vertex-alone` is up at dispatch, check that the two
     do not claim one cell differently. Do not block on it.
7. **Nothing certifies that should not.**
   - No `Crosses` body or pinned refusal moves to `Embedded`, across the suite's negatives and the
     tour's three benches.
   - Each move is explained by the reading.
   - Check the witnesses: the 24 asks, and half 0's re-pin.
8. **CI on the frozen head.** Kernel must be red only on main's known reds:
   - the cone-legs row;
   - `offer_rows`;
   - `square_search` (intermittent);
   - the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
   - the timing bar;
   - the two P1 slow rows that have their own lanes.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-two-shared-arcs-<a|b>`, as your dispatch names it. Never merge
  that branch.
- Use the dev profile.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached and poll it in the foreground.

**Report**, in at most 120 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/two-shared-arcs.md` and push. Do not name your model.
