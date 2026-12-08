# Review: PR 8744 (`heldrecords/lineage-read`), frozen head `b0b5cc027`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the lane's brief, `briefs/lineage-read.md`, on `origin/heldrecords/briefs`
- the row it closes, `the-partings-read-back-leaves-a-lineage-it-does-not-follow`, plus the PR body with its stage inventory
- PR 8687 (spell-parting), whose read-back this extends

Review `git diff origin/main...b0b5cc027`.

**What it claims:**
- The stage inventory is complete. Every stage between the clone and the read-back is either followed, or "mints nothing that survives": setopfinish, zip, split_cones, share_points/movefac, finish_output.
- Missed stage 1, witnessed in four sweep fixtures: `rest_on_boundary`'s split of a boundary edge was in no `Minted` list.
- Missed stage 2, by reading only: `Remerge::fold`'s join rows read through bare `output_input_end`.
- The fix: `part_riders` returns `PartingLineage`, `rest_on_boundary` returns its (piece, g) row, and one `read_back` closure serves the first join rows, the parting, and the remerge join rows.
- `LineageUnread` stays a typed defect.
- Movers: none.

**Claims to falsify:**
1. **"Mints nothing that survives."** For each of the five stages, check the claim that each kill keeps a survivor's key. Try to build a case where it doesn't: a merge whose surviving key is the minted one, or a zip that keeps the second side's key.
   - If you find one, it reaches `LineageUnread`. Build it on a real fixture if you can.
   - If it is not a defect today, say whether a test pins the "keeps a survivor's key" invariant. If none does, that is a finding.
2. **Missed stage 2.** It is by reading only. Build a witness: a join onto a parting's twin, a division piece, or a boundary piece, after `merge_after_parting`. Show base drops the row and head keeps it. If no witness is reachable, say why the code path exists.
3. **The pin.** Check that `every_cell_the_parting_mints_roots_at_a_cell_it_came_in_with` goes red without the fix (the lane says it does), and that it would go red for stage 2's omission too. If not, a second pin is owed.
4. **Keys unchanged.** Run the spell-parting row-key pins at default and 1e-12.
5. **Conflict with PR 8734 (crossings-one-key, under review).** That PR changes `split_edge_onto`'s signature, adding `onto: VertexKey`, and makes `rest_on_boundary` land on `v`. This PR changes `rest_on_boundary`'s return value. Merge `origin/heldrecords/crossings-one-key` (head 7b6e0003e7) into this head locally.
   - Report whether it conflicts.
   - Report whether the combined code keeps both behaviours: the piece lands on `v`'s key, and the piece's lineage row is returned.
   - Report whether the pin passes on the combination.
6. **Evidence.** The sweep c–z slow set at 1e-12 was not run. Run the parting, slit, keel, rim and dome/tube modules locally at 1e-12, base vs head, and report built→refused.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-lineage-read-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
