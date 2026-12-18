# PR 9004 (claim-types): fix pass 2

(ONEROUND orchestrator) Both delta reads of the frozen head `7a06d9b81e` are in. Each says APPROVE-WITH-FIXES with no MAJOR, and each confirms that every fix from pass 1 holds and that the hosted reds are main's. This list joins their findings. A finding both reports raise appears once. Read both reports in full:
- R1: `review/PR-9004/delta-report.md` on `oneround/review-claim-types-ad1406bb` @ `904ca63fd5`;
- R2: `review/PR-9004/delta-report.md` on `oneround/review-claim-types-1ad76b3f` @ `7e9fac39c9`, with its `delta_probes.rs`, `delta_mutants.py/.out` and `tally_cmp.py/.out`.

Point your rows at those probe files; do not copy their text into the tree. Merge `oneround/ev-definite-sign` (and through it main) first if either has moved.

## Fixes (all taken)

1. **The floor sits inside the range the claim holds** (R2 MINOR 1, R1 NOTE 2). In 1,393 of 20,000 random segments, `AllNonzero::floor` lies above the low end of the range the claim holds, by up to 4.4e-16. The door is handed a middle and a half-width, and that round trip is not exact. Make the claim hold the range the door decided, and have `over` compare against that same range. Add a row that sweeps R2's random segments and asserts `floor ≤ low end` every time.
2. **One read of the margin** (R2 MINOR 5, R1 NOTE 1). `AllNonzero::margin` comes from the result of the door that decided, not from a second `sign_within` under `NO-DECISION`. The `near` expression is written once, and the `Err` arm that cannot be reached goes.
3. **A point that is no number is never known** (R1 MINOR 2, R2 MINOR 4). Refuse a non-finite point where it is placed: a known point's constructor, and `Region::holding`. Rebuild the `SomeRefused::NoDistance` row on a finite construction. Then `Region`'s doc ("every point known on it") is true; check it says so.
4. **Rows for what no row reads back** (R1 MINOR 1, R2 MINOR 2). Each mutant below survives today and must go red on a row:
   - `AllNonzero::over` returning its old reach (read `reach()` of what it returns, and ask `at` of it);
   - `AllNonzero` holding another band, and its `band()` and `against()`;
   - `at` handing on another band;
   - `of_face_region` placing no edge point;
   - an uncertain comparison passing. This needs a row off `f64`, at an enclosure scalar; R1's `dp6` is that row. This replaces the PR body's sentence on it.

   Then plant all of both reviews' mutants again and list each with its row.
5. **`all_as` collides with a name in topo** (R1 MINOR 3, S1). `topo/src/splitting/spline_arc.rs:192` has a private `fn all_as` with another meaning, which topo's roster declares. Rename the claim door to a token no other call shares (the roster's convention), and declare it where the roster needs it.
6. **The clippy fence holds what it says** (R2 MINOR 3). Today:
   - any reason text passes, since nothing reads `known-point:`;
   - a third constructor added in `extent.rs` would fall outside the list.

   Make the reason's prefix checked by the lint or by a gate, and key the fence on the type or a complete list with a row that fails on a new constructor. Say in the PR body why the conic census needed a by-name skip, and why `system-libm-scopes.counts` moved. R1 NOTE 3 says the `#[expect]` scope is counted as a system-libm scope; cite the existing row `the-system-libm-gates-do-not-hold-a-scope-by-what-it-covers`.
7. **Tallies on the final head** (R1 S9). Re-take topo and sweep with your meter on the head after this pass, against its main parent, at ε 1e-9 and 1e-12. Put them in the body in place of the pre-merge figures. R1's and R2's tallies (geom-brep, step-import and topo identical) can be cited.
8. **Smaller items:**
   - R1 S2: `at_least` sits under the `NO-DECISION` marker, whose word is wrong for an exact order. Use the marker the gate keeps for an exact order, or name why there is none.
   - R1 S5: add a curved-reach row whose range has width (an arc off the axis).
   - R1 S8: the interval row is a plan's unit, not a filed row. File it, or cite the row that holds it.
   - R1 NOTE 4: the README bullet names three kinds of known point and the head builds two. Leave the bullet (it is PR 7948's text) and make sure the unsigned-carrier row says it.
   - R1 NOTE 5: the tilt row cites a probe file on `oneround/briefs`, which never merges. Keep its numbers and drop that pointer.
   - R1 S11: have `apply_meter.py` refuse a checkout that is not a scratch.
   - Every other style item at your judgement, each named in the report.

## Not taken

- R1 S10 (the carrier cloned into every claim): fine today. Add a line on the face-pair row so that unit weighs it.

## Then

One push. Run the whole workspace suite and the gates, and say which reds are main's by name. Report the head and every mutant with its row. Reviewers do not see this file's mapping of findings; do not name either review's arm.
