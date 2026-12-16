# DELTA review 3: PR 9314 (heldrecords/at-rest-table-reach), 67bd06e373 → 2855f1ca21

Follow `docs/prompts/reviewer-style-lane.md` and `briefs/common.md`.

Delta review 2 (67bd06e373) found two problems in the unguarded `chart_hull`:
- MAJOR-1: a sphere zone between two rims reads to both poles and glues.
- MAJOR-2: a wrap-back wall reads LocusOnly.
It also found MINOR-1 to MINOR-3 and S1 to S10. Its probes, Q1 to Q5 with REVIEW_MUT switches, are on `heldrecords/review-at-rest-shared-run-d2a9c4` (73881a1f8).

The fix pass replaced the hull with a different reading. Read the rulings it was built against, in `briefs/at-rest-shared-run-fix2.md`: the brief, its addendum, and the 17:40 and 18:35 rulings.
- **The enclosure.** Each side's run is a first-exit enclosure [lo, hi], capped at the quarter turn and decided at both ends. It answers only where the two ends agree; otherwise it refuses `RunStraddles`.
- **A face off the locus** reads (0, 0).
- **The locus's runs** are read from `line_runs_through_both_faces`, the one core behind the door's gate.
  - A face holds a run where its station is in it or on its boundary. My ruling narrowed this to seam edges, unless a boundary lying along the locus still reads lo = 0.
  - A step at a run's end belongs to that end vertex.
  - With no shared run the answer is LocusOnly.
  - A run unread in band reads InBand; any other unread run reads RunUnread::Crossings.

Check:
1. **The old MAJORs.** Re-run Q1 to Q5 against the head. MAJOR-1 and MAJOR-2 must refuse in band or answer correctly. MINOR-1 (the complement) must read its own side.
2. **The enclosure's soundness.** Can the true run lie outside [lo, hi]? Try loops lifted across a seam, a ring, a slit face with several runs along the line, and rims tilted across the locus near and away from its ends.
3. **End exclusion.** Can a step that is excluded as "at a run's end" hide a defect? Look for a tangency running to the tip with the sheets parting below band near it, and for a crossing misread as an end because the faces' runs are read wide.
4. **"In the face or on its boundary".** A true boundary edge lying along the locus must read lo = 0. Check the pin, and look for a pose where a boundary run joins two runs that should stay apart.
5. **InBand versus RunUnread.** The sliver pin now refuses at `bool_contact_edge`. Confirm it is typed and in band. RunUnread::Crossings is unpinned: find a fixture if you can.
6. **One reading.** Confirm the door's gate and touch_reach_of read the same crossings (the pin `the_door_and_the_shared_run_read_one_lines_crossings`), and that no second reader of the line was added.
7. **The quarter cap.** The value pin and the drift bound (contact_verify.rs:739): is the 19% condition stated or caught?
8. **Rows filed.** Check each is accurate:
   - `the-tangent-table-is-read-over-the-box-overlap-where-the-faces-share-no-run-of-the-line`;
   - `a-short-rod-touching-along-a-ruling-refuses-classification-invariant-at-1e-6`;
   - the dated note on REACHHOLD's census row.
9. **Evidence.** The lane reports round 11 with no built→refused and no refused→built at either ε, base fa80041d69. Two 1e-12 sweep slices hit the 3-hour cap and were re-run on the fast set. Spot-run the round-8 rim tests, the 40 restored tests (a sample of them) and the movers at both ε locally.
10. **Style.** Review the delta as reviewer-style-lane.md asks.

Lead with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. The PR also waits on Ev's PR 9384; that is not yours to judge. Push probes to a `heldrecords/review-at-rest-shared-run-d3-*` branch, not to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
