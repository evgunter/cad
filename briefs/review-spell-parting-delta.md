# Delta review — PR 8687 (`heldrecords/spell-parting`): the review fixes, `56e8629b8` → `a64359af0` (code head `ebd5dffd1`)

Two Opus seats (A and B) approved PR 8687 at 7ce25c6d2 with fixes. A then approved the delta at 56e8629b8. Their findings are summarised in the PR body's review-fixes section. You review **only the fix delta**:

```
git diff 56e8629b8 ebd5dffd1 -- crates scripts
```

Read it against `origin/main` for the merge of main at merge base 77ad9991b.

Read first: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (the style section applies to the delta only); the PR body.

**What changed in the kernel:**
1. `output_input_end` now returns `Result<End, Unspelled>`. `Unspelled` has two variants:
   - `Minted`: the ledger's `Incidence` holds the edge and no input does;
   - `Lineage`: anything else that goes unread.

   It reads `Descendants::along` backwards and walks faces through `Minted::root`.
2. `join_input_edge` now calls `output_input_end`. **This changes behaviour**: a class-Zero join onto a chord along a dropped input edge now records its CarrierJoin row, where before the row was dropped.
3. `part_riders` keeps Minted lists. `Division.minted` records crossed loop edges' pieces. The row is typed inside `Backed::Own`.
4. A new defect variant, `EdgeInFaceGap::LineageUnread`, replaces the face's JoinDesync.

**Claims to falsify:**
- **(a) The new CarrierJoin row.** When a join lands on an `along` chord, is it honest: the right input edge, the right relation and site, and a discharge that proves? Build or find a fixture where it fires (the lane's hosted probe says no verdict changed, so check whether any test reaches it). Does the row survive `rows_name_input_cells` and the census, and does every consumer of join rows accept it?
- **(b) The Minted/Lineage split.** Is every Minted read a true clone-stage mint, and every Lineage a real gap? Can a mint the op made be classed as Lineage, or the reverse?
- **(c) Crossed-edge pieces.** Mutate `Division.minted` so it drops crossed pieces, and see whether anything goes red. If nothing does, say so; the P2 row is meant to own this.
- **(d) Minted::root on faces.** `desc.fragments[op].root` must give the same answer as the old hand loop everywhere the suite reaches it.
- **(e) Evidence.** The lane reports base 77ad9991b vs head ebd5dffd1, default ε and 1e-12, 11228/11228 both sides, no verdict diff. Spot-check by re-running the slow keel/parting/slit/join modules on both sides.
- **(f) Tracker.** The P1, P2 and P3 rows exist. The onecopy fold is right. Closing `editor-core-cannot-name-a-partings-result-cell-row` is justified. Unparking `plane-lines-cite-the-partings-own-row` is correct.

Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared `/tmp` scratchpad. Foreground rule: never end your turn while background work is running. Launch anything over 600 s `setsid`-detached. Probe commits go to `heldrecords/review-spell-parting-delta-<6 hex>`, never to the PR branch. No model names, including in commit trailers. No email or personal identifier anywhere.

Report in at most 100 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- your answer on each claim;
- findings as MAJOR, MINOR or NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section (sure/likely/unsure);
- the probe rows.
