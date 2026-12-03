# EMBEDCORNER: review of PR 8142, second-order-arm (dual review; you are one of two)

PR 8142, branch `embedcorner/second-order-arm`, **frozen head named in your dispatch**, base
main.

- **Units, built as one arm:**
  - `work/embedcorner/a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth.md`
    (the vertex half);
  - `work/embedsmooth/the-second-order-arm-certifies-a-declared-wedge-0-edge.md` (the edge half,
    EMBEDSMOOTH's row, built here by agreement).
- **The other reviewer** reads the same head with this brief. You do not see each other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md` in full. It is the second half of this review, and
  its output section is owed.
- The PR body: the record.
- The diff, `git diff $(git merge-base origin/main <head>)...<head>`.
- The implementer brief, `briefs/second-order-arm.md` on `origin/embedcorner/briefs`. It carries
  the spike's five pitfalls, which are binding.
- The spike, `measure/second-order-spike.md` on `origin/embedcorner/second-order-spike`.
- The measurements on `origin/embedcorner/second-order-arm-measure`.
- PR 8097's reviews (`review/tied-vertex*.md` on `origin/embedcorner/review-tied-vertex*`):
  the tie fact this arm reads, and its known `kappa_rel` gap.
- DESIGN.md's `[topology.tiers]` tied-vertex and second-order sentences, and ERROR-DESIGN E7's
  local certificates.

**Why this is a dual review.** This is a new local certificate, E7's third. A certificate
taken wrongly certifies a self-intersection. Assume it can be wrong in a way its rows do not
see.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants),
and mark it HOLDS, FALSIFIED or UNSURE with evidence.

1. **Taylor's argument holds at each of the three shapes** (a wedge-0/2π edge, a plane face's
   kept horn, a vertex two faces share alone). At each:
   - the zero or vertex lies on the separator to the band;
   - the first-order rate is zero to the band, as tier 3 decided;
   - the second derivative is enclosed over the whole cell and decided one strict sign.

   Check that the concession (what goes unread lies within the band of the other face) is
   true when the sagitta at tier 3's run only just clears K·ε. Build a body whose two curves
   meet just past the run.
2. **Pitfall 1: the lever is tier 3's run, never the cell's.** The edge half uses `extent_of`;
   the tie uses its arm.
   - Try a cell far smaller and one far larger than the run.
   - Try a run tier 3 kept short where the true contact continues past it.
3. **Pitfall 2: the horn encloses the piece leaving the vertex inside R**, using `HORN_PIECES`
   and "every later piece missing R".
   - Construct an edge whose later piece comes back into R.
   - Construct one whose leading run is longer than `HORN_PIECES`.
   - Is either read wrongly, or refused?
4. **Pitfalls 3 and 4.** An undecided or unbounded enclosure splits. No in-band reading is
   taken from a cell's lower bound. Find a path that certifies or refuses from a cell's bound
   where it should split.
5. **Pitfall 5: the direction is the fact's,** the `Cusp` face side, or the tie's ray ×
   parting.
   - Mirror each witness, reverse its orientation, and swap which face is A.
   - The verdict must not change, and the sign must follow the fact.
   - Try a tie whose parting is near zero or near the ray.
6. **`tied_apart` (vertex shared alone).** Try:
   - a vertex shared by three faces;
   - two faces sharing the vertex and an edge;
   - faces whose corner sides leave ψ at a sine just past the band;
   - one side on each face that is a line (coincident lines are `StraightPair`, with no fact).
7. **The `kappa_rel` gap.** A horn on a face that is also a second face's corner at an angle.
   The PR says the second face is not read and "stays as it was". Confirm that nothing
   certifies from the in-plane part where the out-of-plane part could close the gap.
8. **Nothing certifies that should not.**
   - No `Crosses` body or pinned refusal moves to `Embedded`, across the suite's negatives
     and the tour's benches.
   - Each move to `Embedded` is explained by one of the three shapes.
   - The spike's fat∖thin `Crosses` at 8.9e-16 (the TANG open row): what does it read now,
     and why?
   - Near misses: curvatures one band apart, both ways.
9. **The mutants reproduce.** The guards listed in the implementer brief each red a row. Add a
   mutant that levers at the cell's run, and one that encloses the hull, if the lane's set
   lacks them.
10. **The sign home.** No fifth policy over `tied_germ_turn`'s Zero/Singular
    (`a-germs-second-order-sign-is-spelled-twice`).
11. **Composition with PR 8153 (tied-interim).** The orchestrator ruled that the interim's
    refusal fires after the first-order separators, only where the pair would split. Check
    that this arm's separators, placed before that exit, leave its refusal exactly where the
    arm is undecided. Check too that the refusal shape `Uncertified { shared, arm: SecondOrder }`
    matches. Read 8153's branch as it stands at dispatch; do not block on it.
12. **CI on the frozen head.** Kernel must be red only on main's known reds:
    - the cone-legs row (`work/green/`);
    - `recourse_roster`;
    - `offer_rows`;
    - `square_search` (intermittent);
    - and, if this PR edits `self_intersection_proves_injectivity.rs`, the two inherited
      slow-set rows `a_cone_cut_out_through_its_base_…` and
      `a_nodes_corners_hold_and_its_lens_refuses`.

    Show any other red on main or attribute it here.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-second-order-arm-<a|b>`, as your dispatch names it. Never
  merge it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any
  job over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 120 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit the report as `review/second-order-arm.md` and push. Do not name your model.
