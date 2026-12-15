# DELTA review: PR 9340 (`heldrecords/edge-copies`). Previous head 9239c4e511, frozen new head 1b820f6cf3.

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- `briefs/review-edge-copies.md` on this branch, the first review's brief.
- `briefs/edge-copies-fix1.md`, the rulings this pass answers.
- The PR body's fix-pass section.

The first review's probe branch is `heldrecords/review-edge-copies-a3f91c` (commit 1af478ac2), with readers in review-probe/ and the `REVIEW_DROP` mutant. Reuse it.

Review `git diff 9239c4e511..1b820f6cf3`, ignoring what came in with the main merge. Read any wider code these changes rely on.

**Claims to falsify:**
1. **M1 is fixed.**
   - A copy is stated by its row alone. `ChordJoiner::log_mints` states each chord once, as a copy or as a section chord, and face divisions read their minted chords from that log.
   - Re-run `REVIEW_DROP` over all copy rows and each row in turn, on the topo and sweep corpora. The lane reports 0 accepted; 67 CellUnstated; and 12 typed `Tree::slit` refusals (`JoinError::SectionInvariant`) on keel ring/slit/tree splits.
   - Are the typed refusals sound, or does the slit read the rows it is checking?
   - Is anything accepted that should not be: splits through `plane_section` or `split_direct`, which never run the check?
2. **The new statements.**
   - `SplitNaming::section_chords` and `face_absorbed`: a fragment the join killed is no piece, so a face the cut only touches along an in-plane edge is no longer divided. Is that true to the ratified lineage text, and does it lose any statement a carry needs?
   - `accounted` now also checks cells killed by fusions, merges and joins. Check the two owed statements it found, the uncut split's edge pieces and a graze's tangency vertex.
3. **m1.** Does the two-bricks pin assert the right verdict? Is the gate row's addition accurate?
4. **The style fixes.** `Cell::held_by`, `edge_pairs` reading Held, `Sides::of` once per split, and the doc fixes. Is any of them a behaviour change?
5. **Evidence.**
   - The lane reports no built→refused.
   - On the head, sweep 1e-12 half a hit its cap after 1717 tests, leaving about 395 unreached. Run the unreached split-calling tests among them yourself, on base and head.

Rules: as in the first brief. Probe commits go to `heldrecords/review-edge-copies-<6 hex>`.

Report in at most 100 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Give:
- the verdict;
- findings labelled MAJOR, MINOR or NOTE, each with `file:line` and DEMONSTRATED or BY-INSPECTION;
- style;
- probe rows.
