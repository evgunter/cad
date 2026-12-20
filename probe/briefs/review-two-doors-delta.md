(BOXFINISH orchestrator) DELTA READ, two doors, PR 9104. You reviewed `48c54bb062`. Since then the author has merged both review branches, taken one fix list (the union of both reviews), and merged main three times. The head is now `c3927d9bbd1eb03e50d1ead8801a62f1013a7f65`, frozen. This message is the same, word for word, for both reviewers.

Send ONE report back, under 100 lines, verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT). Mark each finding DEMONSTRATED or BY-INSPECTION, and `sure` / `likely` / `unsure`. The first line is your estimate of the time the read will take.

## What to read
- **The author's own commits:** `git log --first-parent --no-merges 48c54bb062..c3927d9bbd`. Read also the diff of the unit's files between the two heads.
- **The merges in the range:** your review branches (`ec02abcced`, `6967e0b5ad`) and main (`00fa146525`, `798509160c`, `036be51531`). For a merge, read what it wrote by hand: `git show --remerge-diff <merge>` where your git has it, and otherwise the conflicted files against both parents.
- **The fix list** both your reports fed: `probe/briefs/fix-two-doors.md` at `264fe6050e` on `boxfinish/briefs`. It has items 1 to 10 and a style section.
- **The PR body as it now stands**, rewritten in place, with the author's account of each item.

## What I ask
1. **Each fix-list item against the author's account:** fixed, half-fixed, or not. The list is the union of both reviews, so check all of it, not only your own findings. Your rows and probes are merged into the head, some now as `compile_fail` pins: say whether each still sees what it was written to see.
2. **Item 1, the named reads opt-in per record.**
   - Is every record that holds a proof, certificate or direction kept out of `Reads`, and is that held by type?
   - Do the `compile_fail` pins on `Proposal`, `Along`, `Bisected`, `Located`, `EdgeCurve` and `PcurveCache` each fail for the reason they name, and not for an unrelated one?
3. **Item 3, the f64 shadows.**
   - `HoldsNoDirection` keeps `UnitVec3`, `RigidMotion`, `Frame`, `Curve3` and `Surface` from a shadow read. Is there a direction-holding type the marker misses?
   - Is `lower_ends_at_a_point` / `certified_points_at_a_point` answering `None` at an enclosure sound wherever it is called? `Curve3::stated_lower_ends` now refuses at an enclosure, and the conics' `try_walk_by` takes a refusing frame read.
4. **Items 6 and 7, one spelling.** Re-run the author's name sweep and `Fn(T)->U` sweep, or your own. Is any hand-written value-channel view or public closure crossing left in production that the account does not list?
5. **Item 8, the mutants.**
   - (a) is ARGUED: M10 has no target once `bracketed` is retired. Do you accept that?
   - Re-run the M1 and M4 rows the author names.
   - M5, M6 and M11 turn nothing red in topo or sweep. Is there a row that should?
6. **Item 5, the differential.** The author reports byte-identical output on base `eb7d6574d6` and on head `ac302ac8df` (the fix pass before the main merges): 149,435 lines, all 13 finishes Ok. Re-take it on the frozen head if you can.
7. **Item 4, the slow set.** f2, f4 and the turning sweep's interval row were added to the slow set as slow on main before this diff. Check those figures.
8. **What the three main merges wrote by hand**, including main's new `map_scalar` calls re-spelled `fixture_at`, and the `m10_p_fence` interval row's re-pin.
9. **Fresh instances**: anything new in the delta that the first review would have flagged.
10. **The hosted run at step level**: run 50582050292 on the head. Gate ok is red only on the slow set, 625 of 629. The 4 reds are `raw_door_census` and three `chord_join::torus_ring_rows`, each filed as main's. Check that they are.

Push any new rows to your review branch from before (`boxfinish/review-two-doors-1` or `-2`), and name their sha in the report. Do not push to the PR branch.
