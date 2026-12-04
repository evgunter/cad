# EMBEDCORNER: review of the arc-overlap-tie PR (single FULL)

Branch `embedcorner/arc-overlap-tie`. **The frozen head and the PR number are named in your
dispatch.** The base is main.

- **Unit:** `work/embedcorner/a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses.md`.
  The row closes on the branch.

**Read:**
- `docs/prompts/reviewer-style-lane.md` in full. It is the second half of this review, and its
  output section is owed.
- The PR body: the record.
- The diff: `git diff $(git merge-base origin/main <head>)...<head>`.
- The implementer brief: `briefs/arc-overlap-tie.md` on `origin/embedcorner/briefs`, and its
  ruling (option 1).
- 8097's reviews, `review/tied-vertex*.md` on `origin/embedcorner/review-tied-vertex*`, on why
  `HigherOrder` refuses.

**Why FULL.** This changes what tier 3 admits. A coincident curved pair that `settle` passes
is checked by nothing if tier 3′'s new lane does not read it. Believing that takes more than
reading the code.

Falsify each claim below by execution where you can (constructed bodies, probes, mutants).
Mark each HOLDS, FALSIFIED or UNSURE, with evidence.

1. **One predicate.** `settle` passes a curved pair exactly where the census arc–arc lane reads
   it, through one shared "coincident to the band" test in one home.
   - Find a pair `settle` passes and the lane does not read: a tie nothing checks.
   - Find a pair the lane reads and `settle` still refuses.
2. **Coincidence.** Test each of these:
   - arcs on one carrier, overlapping;
   - arcs on one carrier, touching only at the vertex;
   - two circles of equal radius on different carriers, tangent at the vertex;
   - circles with radii one band apart;
   - coaxial circles one band apart in height;
   - a circle against an ellipse that osculates it.

   Only true overlaps pass. Check one ulp each side of the band.
3. **The witness row reaches the finding it pins.** The slow row
   `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent` gets past tier 2 and the
   certificate, and fails tier 3′ with `UnrecordedContact { EdgeEdgeOverlap }` alone.
   - Is the record owed exactly the overlap arc?
   - Read the heldrecords row `a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair`
     against this result.
4. **Territory.** The census belongs to more than this program.
   - Did the lane leave a dated note on the owning program's log?
   - Does the new lane break any row of that program?
5. **Nothing passes that should refuse.** Across the suite, no union or body that refused at
   tier 3 now finishes without a tier 3′ finding, unless the PR shows it is truly embedded with
   its records complete. List every move.
6. **Mutants.**
   - Each guard in the PR's table reds its row.
   - Run the guards in pairs as well as singly.
   - Add a mutant that makes `settle` pass every curved `HigherOrder`. It must red a row.
7. **CI on the frozen head.** The kernel must be red only on main's known reds:
   - the cone-legs row;
   - `offer_rows`;
   - `square_search` (intermittent);
   - the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
   - the timing bar on `a_cylinder_resting_on_a_box_top…`.

   The witness slow row must now pass. Check that the PR names it, so that CI ran it.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Put probes on `embedcorner/review-arc-overlap-tie`. Never merge it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any
  job over 600 s `setsid`-detached, and poll it in the foreground.

**Report** in at most 100 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/arc-overlap-tie.md` and push. Do not name your model.
