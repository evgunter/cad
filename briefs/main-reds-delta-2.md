# PR 9825, delta read 2: one walk of a run's pieces

You reviewed this PR and read its first fix pass. Fix 2 (`f7c35c582`) I read and accepted. Main has since landed PR 9953 (the end rule asks a span's ends first, as one question) and PR 9799 (`carrier_distance::between`, a second walk of the same pieces), so a third pass merges main and writes the walk once. The head is **`bc69dc2725`** on `oneround/main-reds-fix3`, frozen for you. What the lane was asked for is `briefs/main-reds-fix-3.md` on this branch. Its mutants, count tables, the row for `between` and the PR's body are still to come: do not report their absence.

**Read** `crates/geom-brep/src/curve_face/carrier_distance.rs` whole, its rows in `slack_end_rows.rs`, and every caller of `run_within_reading`, `run_on`, `run_on_curve` and `between`; and what the merge decided in the files that conflicted (`git show --remerge-diff bc69dc2725`). Not main's own text.

**Claims to falsify:**
1. **`On` and `Stays` are certificates:** no run with a point past the band's zero reads so, however its pieces settle, at `f64` and at `Interval`.
2. **`Off` from the walk and `Leaves` rest on a point read** past the zero.
3. **A run reads the same from either end,** but for the diagnosis it carries. Look at the arithmetic of the middles too.
4. **Nothing that main decided is lost.** A run that read on or off at `f7c35c582` or on main (`111c03afeb`), through either caller, reads the same here. The change from depth first to level by level costs no certificate, the budget included.
5. **A piece in the gap settles only where no point of it can be decided off,** and its reading keeps the run from being certified.
6. **The record is right:** what stands on the node after each answer is what the answer rests on, for both callers.
7. **No caller needed the two walks to differ.** The end rule stopped at the first middle in the gap before; say what its going on costs, and whether any caller read that stop.
8. **The conflict resolutions** keep main's end rule, counts and docs whole, and every doc sentence about the walk is true of it.

Also `docs/prompts/reviewer-style-lane.md`, on this delta.

**A run to share.** The lane has one machine and the slow sets are long, so take half of them on this head, in the background while you read: `topo` and `sweep`, slow set, default ε, `--partition hash:2/2`, built as the nightly builds them (opt 2, line tables) with a job count your memory holds, each test capped at 30 minutes as `.config/nextest-nightly.toml` caps it. The lane takes `hash:1/2`. Check a red against the list in the PR body's Runs section, which was taken whole on `f7c35c582` and names an open row for each; only one that is not on it needs a look. Report the walk as soon as you have read it, and do not hold that report for the runs.

**Report:** `review/PR-9825/delta-2.md` on your review branch: the ladder verdict; the claims; MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION; then Style. Do not name your model, and put no co-author trailer in your commits. Send the session that dispatched you the sha, the verdict and the counts, and a second short message when the runs are in.
