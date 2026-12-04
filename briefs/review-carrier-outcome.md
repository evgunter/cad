# EMBEDCORNER: review of the carrier outcome (PR 8191, phase 1; dual review; you are one of two)

Branch `embedcorner/closed-curve-vertex-alone`. **Your dispatch names the frozen head.** The base
is `embedcorner/lens-second-order` (PR 8188), or main once 8188 has landed.

- **Ruling** (Ev, PR 8191, 2026-12-04): read a tied vertex at second order through one face's
  carrier, as a third outcome of `sign_on`'s `Zero::Point` arm, and later retire `tied_parted`.
  The ruling is settled. Do not re-argue it. Review whether this code implements it soundly.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's
  work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full. It is the second half of this review, and its
  output section is owed.
- The PR body: the record, with both designers' `For Ev` sections and Ev's answer.
- The diff: `git diff $(git merge-base <base> <head>)...<head>`.
- The implementer brief, `briefs/carrier-outcome.md` on `origin/embedcorner/briefs`. Its
  pitfalls and guard list are the spec you hold the code to.
- The designers' finals: `design/closed-curve-crease.md` on
  `origin/embedcorner/design-closed-curve-crease-a` (`9ccada3b`) and `-b` (`13212650`).
- The measurements, on `origin/embedcorner/closed-curve-vertex-alone-measure`.
- `work/embedcorner/log.md`, the 2026-12-04 class entries:
  - a sufficient condition coded as a reading's definition;
  - a relaxed refusal guarding a downstream door (8189);
  - false cover disclosures: four this sitting (8159, 8188, 8190, 8195).

**Why dual.** This is a new certificate. A wrong one certifies a self-intersection. Assume it can
be wrong in a way its rows do not see.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants). Mark
each HOLDS, FALSIFIED or UNSURE, with evidence.

1. **The argument.** The outcome is Taylor's theorem on ψ∘Φ. The first-order rate is taken across
   the free side, and half the second-order rate along the tied side, levered at the tie's arm.
   - Check the doc's statement against the code, term by term: which rate, over which set, at
     which lever, against which band.
   - Find any cell where the code's premises hold and the faces still meet.
2. **The near misses.** Each must be refused, or read only when the true sign holds past the
   band. Build each yourself; do not rely only on the PR's rows.
   - The wall's edge bent toward the cap.
   - The cap's edge bent into the bore against a rising wall.
   - The curvatures one band apart, both ways.
   - Each mirrored, reversed, and with A and B swapped.
3. **The two sides' sign.** The free side's first-order sign and the tied side's second-order
   sign must agree. Build a cell where they disagree. Is it refused?
4. **Guards and mutants.** The brief lists seven guards:
   - the sign agreement;
   - the strict comparison against K·ε;
   - the tie's arm, not the cell's;
   - the leaving piece, not the hull;
   - split, not refuse, on an unbounded enclosure;
   - the tie found from the fact;
   - the partner edge on the separating face.
   Each must have a mutant at its real use site and a row it reds. Run the mutants in pairs as
   well as singly.
   **For every disclosed cover or "completeness only", build the input that reds the covered
   guard with the cover intact.** If you cannot build it, say what you tried. Four such
   disclosures were false this sitting.
5. **The shared helper.** `curving` and `curves_off` are factored out so that
   `second_order_edge` and the outcome share them. The edge half's verdicts must be unchanged.
   Check its rows, and its asks in the census.
6. **What the old `None` stopped.** Before this PR, the `Zero::Point` arm returned `None` for
   these cells. Find every downstream reader of that arm's result: presentation, `sharing`, the
   composed exits, the tie arms, `tied_parted`. Did any of them rely on `None` here to refuse or
   split a case that the new sign now lets through unread? This is the 8189 class: a relaxed
   refusal guarding a downstream door.
7. **Through sides.** The brief asked whether the outcome must read a side passing through the
   vertex (8190's two arms) against a carrier. Check the lane's answer.
   - If it says no, build a tied vertex with a Through side that `tied_parted` certifies today.
     Does phase 2's retirement lose it?
   - If it built the reading, hold each arm to the same per-arm discipline as 8190.
8. **The witnesses.** Every vertex ask at 6v3 and 2v1 in the two
   `split_across_a_revolve_seam` rows moves to `Embedded`. Check the end-to-end verdict, not only
   the readings: designer A's caveat was that this had never been measured.
9. **The 4 same-side ties** in `wedge_end_doors::a_nested_aligned_touch_answers_every_op`. Which
   body is each on? A new certificate on the `Crosses` body is a soundness red.
10. **Nothing certifies that should not.**
    - No `Crosses` body, and no pinned refusal, moves to `Embedded`, across the census door's
      90-test set and the tour walk.
    - Every listed move is explained by the outcome.
    - Re-tally the before and after files yourself. Do not take the PR's totals.
11. **8195's P1, on the measure branch only.** 8195's frozen head is merged there. Do its depth
    walks at the cap × wall pair end, and on what verdict? Is that verdict honest?
12. **The texts.** The module's concession, `sign_on`'s doc and the predicate-dimension-audit row
    must say what the code does, after the merge of the base's version of the concession bullet.
    The filed rows (phase 2's retirement, at P1, and the join presentation, at P2) must carry
    enough for a cold lane, including the census plan: the 42 pairs plus 8190's 56 Through asks.
13. **CI on the frozen head.** Kernel must be red only on main's known reds:
    - the cone-legs row;
    - `offer_rows::every_offered_tolerance_passes_just_below_it`;
    - `square_search` (intermittent);
    - the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
    - the timing bar;
    - `band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
      (slow set, filed in `work/green/`).
    Any other red is the PR's.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-carrier-outcome-<a|b>`, as your dispatch names it. Never merge
  that branch.
- Use the dev profile.
- The census's three slowest tests take about 15 minutes each. You may reuse the lane's runs of
  those three if your re-tally of the others agrees with its.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached, then poll it in the foreground.
- Messages between sessions have been lost this sitting. Commit and push your report before you
  send it.

**Report**, in at most 140 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/carrier-outcome.md` and push. Do not name your model.
