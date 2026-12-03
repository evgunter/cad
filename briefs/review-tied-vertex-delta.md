# EMBEDCORNER: delta review of PR 8097's fix pass (single review)

- **PR:** 8097, branch `embedcorner/tied-vertex`.
- **The dual review** (A and B) read frozen head `4b7bf86dd5`. The fix pass ends at
  **frozen head `8b3d551c95`**, which includes merges of main.

**Read:**
- both dual reports, `review/tied-vertex.md` on `origin/embedcorner/review-tied-vertex-a`
  and `-b`;
- the orchestrator's adjudication and the `Alike` ruling: `work/embedcorner/log.md`,
  2026-12-03 13:10Z and 13:21Z;
- the PR body;
- the delta: `git diff 4b7bf86dd5 8b3d551c95 -- ':!work'`, minus main's merges. Use the
  merge-base three-dot form where that is clearer;
- the trace on `origin/embedcorner/tied-vertex-measure`;
- `docs/prompts/reviewer-style-lane.md`. Its output section is owed.

Falsify each claim below, by execution where you can, and mark it HOLDS, FALSIFIED or UNSURE.

1. **No undecided tie passes tier 3** (A M-1, A m-2, B MINOR-2/3/4).
   - The parting is read at both bounds of the shorter side's length:
     - zero at both → `HigherOrder`;
     - in band, or the bounds disagree → `InBand`;
     - inf or NaN → `Unread`, with or without a horn.
   - Re-run your old probes (p1–p4, and A's P1–P3: an Interval straddle, inf/NaN, the
     ellipse against its osculating circle). Each must now refuse, typed.
   - Look for any path to a silent pass other than `settle`'s coincident-line exception.
2. **The coincident-line exception is exactly that.**
   - It applies to both sides as line carriers, coincident.
   - The census does read it downstream: `ee_collinear_lane`, and the named row
     `census::tests::an_overlap_with_one_shared_bound_is_owed_its_edge_edge_record`.
   - Try two lines along one ray that do *not* overlap (different lengths beyond the band,
     one ending early). Say whether the census still owes a record, or whether that case is
     legal and passes rightly.
   - The arc/arc coincident case refuses (`HigherOrder`).
3. **Detection is fail-closed** (B MINOR-5, A N2). An undecided sense on a sub-band arm now
   counts as tied. Re-run your sub-`zero` probe.
4. **An escalated corner normal refuses** rather than taking the two-faces reading
   (B claim 2). Check the row and the mutant.
5. **Both faces' corners as one pair: the horn side is kept.** No body reaches it; check by
   inspection or a constructed case.
6. **Check 9's corner arm reads the kept tie from `Tier3Facts`**, so there is one reading.
   A tie tier 3 refused is not read again (N4). Look for any divergence: a pinch whose
   corner arm now reads something tier 3 did not keep.
7. **One-ulp mutants at both strict decisions now red a band-edge row** (A m-4, B claim 7).
   Re-run `detect_ulp` and `order2_ulp`.
   - The PR says scaling only the lower bound reds nothing, by design (the both-bounds
     guard). Check that this is true rather than a gap.
8. **The roster** (A m-1, B MINOR-1). With your every-violation instrumentation, the row
   now reports only main's names, none of this PR's. Check how it escapes: are the helpers
   renamed to `read_tie` / `read_at_corner` so the roster doesn't count them as decision
   sites? Say whether that is honest or a dodge.
9. **The re-measure reproduces**: the trace branch now exists, and gives sweep 1002 ties =
   890 decided + 106 coincident lines + 6 `HigherOrder`. The tour is byte-identical. The
   three moved rows are each argued:
   - `bool5r1_probes`: refused today at the props door, now at tier 3, per the ruling;
   - `bool5r2_wedge_reach`;
   - `neighbours_across_a_closed_edge` (c), already refused on main.
   Nothing valid is newly refused beyond the ruling's one body.
10. **The record.** The rows filed or re-shaped say true things:
    - the higher-order row at P2;
    - `a-sides-departure-is-read-twice-levered-two-ways`;
    - the extended second-order-sign row;
    - CENSUSREAD's consolidated row, with SPLITDOOR's closed into it;
    - BIND's `TieRefused` row;
    - the RESTFRONT row in the present tense.
    The PR body's CI section matches run on `8b3d551c95`: kernel red only on main's rows
    (cone-legs, `offer_rows`, `square_search`, and the roster stopping first on main's
    `containment_test_gap`). Verify the run's head sha.

**Mechanics:**
- Use your own session.
- Probes go on `embedcorner/review-tied-vertex-b`, never merged.
- Use the dev profile for heavy crates.
- Follow the foreground rule.

**Report** in at most 100 lines: a verdict, each claim, findings (each MAJOR marked
DEMONSTRATED or BY-INSPECTION), and `## Style`. Commit it as `review/tied-vertex-delta.md`
and push. Do not name your model.
