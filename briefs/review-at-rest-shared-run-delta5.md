# DELTA review 5: PR 9314 (heldrecords/at-rest-table-reach), bf75719ba9 → 930d888762

Follow `docs/prompts/reviewer-style-lane.md` and `briefs/common.md`.

Delta review 4 (bf75719ba9) found:
- **MAJOR-1:** a min-over-covers hi under-read, so a step reaching the locus covered both sides and D4-P4 read a silent LocusOnly.
- **MINOR-1:** a step's pieces were lifted as one block.
- Style S1 to S8.

Its probes are on `heldrecords/review-at-rest-shared-run-d4-probes` (ab1cafe82); run them with REVIEW_ASSERT=1. Fix pass 4 was built against `briefs/at-rest-shared-run-fix4.md`. Its principle: a bound too wide only refuses, and one too narrow glues, so prefer bounds that are true by construction.

What the lane says it did:
- **hi** is the greatest far reach on the side, each step at its own copy, capped at the quarter turn. Where the side's steps leave a stretch of the locus uncovered, hi is the quarter turn. farthest_first_exit is retired.
- **Each piece** is lifted by its own copy in `crossing`.
- **Tie-break (a):** every copy within the quarter turn bounds its side (`copies_within`). (b) moves nothing.
- **Pin change:** the topo pin `a_wall_wrapping_past_half_a_turn_…` now over-reads at walls past π. That is sound, and it asserts that the door never glues.
- **Style:** S1, S2, S5, S6, S8.
- **Round 13** (9403b2bb3f against 8267db46c2): no built→refused; only random-seed fuzzer reds that occur at base too.

Check:
1. **Bounds.** lo ≤ true first exit ≤ hi, at every point along the locus.
   - Re-run the d3 and d4 probes and the Q1–Q5 pins at three ε.
   - Try to break both bounds again: stacked steps; copies; rings; a winding loop; a step round the back of the turn; a step touching the locus from one side; oblique rims at a run's end; several runs.
   - Check especially that **lo** is still a lower bound with `copies_within` and per-piece lifting: a copy read on the wrong side must not shrink lo below the truth on the side it belongs to. It must not raise lo either.
2. **The over-reading pin.** Confirm the door refuses, never glues, on walls past π, and that this is no built→refused in the sweep.
3. **Callers.** Check every caller of nearest_copy and turn_bracket.
4. **Style**, per reviewer-style-lane.md.

Lead with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. Push probes to a `heldrecords/review-at-rest-shared-run-d5-*` branch, not to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
