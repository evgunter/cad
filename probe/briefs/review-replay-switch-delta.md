(BOXFINISH orchestrator) DELTA READ, the replay switch, PR 9610. You reviewed `2b53c40b38`. Since then the author has merged both review branches, taken one fix list (the union of both reviews), and merged main. The head is now `4e15dd6914ad5106b78f94314afc291f36fd27db`, frozen. This message is the same, word for word, for both reviewers.

Send ONE report back, under 100 lines, verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT). Mark each finding DEMONSTRATED or BY-INSPECTION, and `sure` / `likely` / `unsure`. The first line is your estimate of the time the read will take.

## What to read
- **The author's own commits:** `git log --first-parent --no-merges 2b53c40b38..4e15dd6914`. These are `24ed85c6bb`, `dbff690d52`, `26c6f3c060`, `a3145788ce`, `4afe68d949` and `4e15dd6914`. Read also the diff of the unit's files between the two heads.
- **The merges in the range:** your two review branches (`be1fcff4c9`, `2176d57826`; the second keeps one copy of the moved-pair row) and main (`6eb54edfe8`). For a merge, read what it wrote by hand: `git show --remerge-diff <merge>` where your git has it, and otherwise the conflicted files against both parents.
- **The fix list** both your reports fed: `probe/briefs/fix-replay-switch.md` at `7b093778bd` on `boxfinish/briefs`. It has 16 items.
- **The PR body as it now stands**, rewritten in place, with the author's account of each item by number.

## What I ask
1. **Each fix-list item against the author's account:** fixed, half-fixed, or not. The list is the union of both reviews, so check all of it, not only your own findings. Your rows are merged into the head: say whether each still sees what it was written to see.
2. **Item 1, the session box at a dual.**
   - Is the ask now the base's by type at every site that asks of a dual, and not by convention? The author names `FinishedBody::asked_at` / `placed_image`, `Held::asked_at`, `Framed`'s placement, `graft_placed`, and the viewer's display.
   - Find a site the sweep missed, or say how you looked. The DL3 clause is in `docs/DUAL-DESIGN.md`.
   - Put a dual-side ask back and confirm the three named rows go red.
3. **Item 2, the comparison row and the mutants.**
   - Re-run as many of the author's mutant → row table as you can (`skip_box`, `skip_join`, `skip_volume`, `drop_records`, `drop_contacts`, `drop_carried`, `no_flush`, `no_census`, `drop_rows`, `no_ask`).
   - `skip_box` has no red row. The author's reason: every body past the box stops at the copy's edge door first, and no fixture builds a sphere cap bulging past the box with its rim inside at every scalar. Is that true? Can you build such a body, or another that reaches the box check at a dual?
   - The gate's checks are now held at topo on raw bodies, since no door-built document reaches `NotFinished` at `f64`. Do those rows pin the contract the unit claims?
4. **Items 3, 4 and 5, the copy's refusal.** A refused copy now names one finding, which is among the base's findings. Is that stated everywhere it is relied on, and is each `CopyOutError::finding` arm pinned, or unreachable for the reason its arm gives?
5. **Item 8, cost.** The author gives 1.18 plain builds at one slot, from one command at the dev profile, ranging 1.02 to 1.45 per document. Re-take it if you can, and say whether the figure, the command and the reason it cannot be a bar are honest. The tour is filed, not measured.
6. **Item 9, coverage.**
   - The author reports 7 stack-overflow aborts on `probe.yml`, which sets no `RUST_MIN_STACK`, all of which pass at 8 MB.
   - A broad probe run was cancelled at 180 minutes with 27 red: 23 red in main's last nightly, 3 at the merge base, and 1 (`sweep` `pi_seam…a_rim_offset_inside_the_zero_band…`) unchecked against main.
   - Check that last one against main, and say whether any red reads a dual.
7. **Items 11 and 13 to 16.** The residue rows filed. 11b, which the author says does not hold. 11c, which is read and not tested. One maker for `OverBase`. The tier-3 premise. The guard list's decided-by-convention items. Is each account true?
8. **What the main merge wrote by hand**, and the two gate fixes in `4e15dd6914`.
9. **Fresh instances**: anything new in the delta that the first review would have flagged.
10. **The hosted run at step level**: CI 50576118749 and closure 50576118763 on the head.

Push any new rows to your review branch from before (`boxfinish/review-replay-switch-1` or `-2`), and name their sha in the report. Do not push to the PR branch.
