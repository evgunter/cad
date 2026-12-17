# DELTA review 6: PR 9314 (heldrecords/at-rest-table-reach), 930d888762 → 280418bf52

Follow `docs/prompts/reviewer-style-lane.md` and `briefs/common.md`.

Delta review 5 (930d888762) found:
- **MAJOR-1:** a step that straddles the locus, or whose travel is undecided, pushed its stretch onto BOTH sides. covers_all then believed a side was bounded, and D5-P1 read a definite Arm that was too narrow.
- **MINOR-1:** pieces were placed at nearest_copy only.

Its probes are on `heldrecords/review-at-rest-shared-run-d5-probes` (0f8afe7f5). Run them with REVIEW_ASSERT=1, along with the d3 and d4 probes (d4: `heldrecords/review-at-rest-shared-run-d4-probes`).

This is the THIRD time a review has found this root (a box not wholly on one side was counted as covering a side). The fix is graded against `briefs/at-rest-shared-run-fix5.md`. Its principle: a bound too wide only refuses, and one too narrow glues.

What the lane says it did (in `crates/geom-brep/src/shared_run.rs`):
- **Cover.** A stretch is covered on a side only where a box lying wholly on that side stands over it.
  - A step reaching the locus, or one whose travel is undecided, covers neither side.
  - Its pieces lying wholly on a side cover their own stretch.
  - Every box still feeds lo on each side it reaches.
- **One placement.** Steps, pieces and the hull all go through one placement, at every copy within the quarter turn.
  - copies_within derives its turns from the box and the locus, and fails loud past 64.
  - Seam matching keeps the nearest copy, through the same helper.
- **The cap.** `hi.max(lo)` is gone. An uncovered stretch reading the quarter turn is the only way hi reaches the cap.
- **S4.** The past-half-a-turn pin asserts far ≥ the true far, at 1e-3.
- **New pins:** `a_step_not_wholly_on_a_side_covers_neither` and `a_piece_is_read_at_every_copy_within_the_quarter_turn`.
- **Round 14** is still running as you start (18 hosted runs). Do not wait for it; the orchestrator reads it.

Check:
1. **Bounds.** lo ≤ true first exit ≤ hi, at every point along the locus.
   - Try hardest to find ANY path by which a box not wholly on a side still counts as covering it: through pieces, copies, seams, the hull, rings, stacked or undecided steps.
   - Check that no stretch is covered by a copy that is placed on the wrong side.
   - Check that lo is still a lower bound and was not raised.
2. **copies_within.** Is its derived range complete? Could a copy that matters fall outside it? Is the >64 refusal reachable only by a degenerate face?
3. **Callers.** Check every caller of the placement helper and of turn_bracket, including each one's choice of end.
4. **Style**, per reviewer-style-lane.md.

Lead with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. A MAJOR must come with a probe that reads a definite too-narrow result, or a precise argument for one. Push probes to `heldrecords/review-at-rest-shared-run-d6-probes`, not to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
