# Delta review — PR 9565's zero-run fix pass

Review discipline: `docs/prompts/reviewer-style-lane.md`. Read it in
full. Also read `briefs/common.md`.

**Scope:** PR 9565 (`heldrecords/tangent-lump-shared-run`), the diff
from `0cfbeb4001` to the PR head (`672464776` or later). That covers
the minors pass (`c61143294`) and the zero-run fix pass.

**Background:**
- The earlier FULL review found one MAJOR: at a Zero shared run the
  sector side was read at the bound's own reach (sectors.rs
  `SecondArm::LocusOnly => side(reach).unwrap_or(On)`). Its probe is
  on branch `heldrecords/review-tangent-lump-shared-run-probes`: the
  verdict read In at reach 0.5 and On at reach 1e-4.
- Two designers converged on the fix, and Ev approved the tier 3′
  text (PR 9565 body, "Decided: Question 1").
- The fix spec is `briefs/tangent-lump-zero-run-fix.md` on this branch.

**Check, against that spec and the ratified text:**
1. **Case N split.** The faces share no length of the locus
   (formerly `SharedRun::on_no_run()`). Is it a distinct value, never
   treated as a Zero run, and is its own-reach reading documented and
   filed as a stand-in? Does the at-rest `contact_verify` table keep
   its prior verdict for N?
2. **True Zero.**
   - The line-cone membership drops a Zero-run sheet, so the touch
     gives no side for that bound.
   - The other readers hold `On` as an explicitly marked interim, with
     rows filed.
   - An all-abstain result is a typed `ClassificationInvariant`, never
     `On`.
   - No `unwrap_or` swallows an escalation, refusal or Indeterminate.
   - Does the review probe now give no side at both reaches? Is it
     pinned?
3. **Per side.** A bound reads its own side's run; `Beside` no longer
   levers a bound at the greater side's run. The pair's census/table
   number stays the greater side.
4. **The README.** The tier 3′ sentences match the PR body's decided
   text verbatim, and no status words ("proposed", "pending") appear.
5. **Oblique bounds (the lane's own note).** A run applied to every
   bound direction levers an oblique bound short: the region both
   faces hold reaches run/|sin θ| along it. Is that a defect this PR
   introduces or makes worse, and could it refuse a pose the door
   glued? If so, is it filed? The ratified final state is per-bound:
   min(own face's first exit along d, other face's first exit along d).
6. **Evidence.** The lane's per-test diff vs the merge base: topo,
   editor-core and sweep at default ε, plus 1e-12. Check its claims of
   zero built→refused. Spot-run the rods pin, the slanted-rim rows,
   `a_body_on_a_rods_cap_glues_as_its_rim_reads::*` and the
   witness/lump rows yourself.
7. **Rows.** Rows filed for the stand-ins, and the two P1 rows closed
   with dated sections, per `work/README.md`. `python3 scripts/work.py lint`
   passes.

**Known red:** topo `offer_rows::every_withdrawn_tolerance_stays_withdrawn`
fails on main (green's open row). It is not this PR's.

**Output:** your final message. Verdict MERGEABLE / NOT MERGEABLE, then
findings MAJOR / MINOR / NOTE / style, each with file:line. Put any
probe tests on branch `heldrecords/review-zero-run-delta-probes`.
