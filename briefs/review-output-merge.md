# Review: PR 8682 (`heldrecords/output-merge`), frozen head `a2a2a09d279`, base `main` — single FULL review

Read first: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` IN FULL; the lane's brief, `briefs/output-merge.md` on `origin/heldrecords/briefs`; the row `work/heldrecords/a-boolean-parting-after-the-output-merge-leaves-a-mergeable-pair.md` with its new dated section; `crates/topo/README.md` on the Boolean's stages and tier 3 check 12 (`MergeableFacesAtRest`, Ev's PR 7891).

Review `git diff origin/main...a2a2a09d279` and the PR body.

**What it claims:**
1. **The cause.** The mergeable pairs are curved, on the rod's wall seams. `part_riders` divides a whole-ring wall that the merge had rightly left unmerged; the open band is then mergeable.
2. **The fix.** `boolean/ops.rs` `merge_after_parting` runs `finish_output`'s merge, re-description and join again where anything was parted and the merge finds a group, at both doors that part (the pairwise op and the containment fallback).
   - Records are re-landed through the merge's joins (`records::landings`) with their citations kept.
   - `RowCell::Result` rows are re-read onto the kept face; a kind-changing kill refuses `JoinDesync`.
   - Naming: `Remerge::after` folds the first-stage groups into the second's.
   - New public variant `RefusedRow::PartingMerge`.
3. **The layer.** The merge cannot simply move after the parting, because the parting needs the carried records.

**Claims to falsify:**
1. **The second merge never glues across the parting's own edges.** The two coincident edges the parting minted, and the edge–edge record citing the parting's row, survive at their cells. Build a pose where the parted edge lies between two coplanar or co-cylindrical pieces that are otherwise mergeable.
2. **Every record and row still names live cells after the merge.** Mutate `landings` to drop one record, or skip the Result-row re-read, and see a pin go red. Is a record ever silently dropped where the merge kills a face it is keyed in?
3. **Naming / lineage.** Each live face reads back to its operand's face; merged faces live, absorbed faces dead. Check `Remerge::after` against a three-way chain (a face merged in stage 1, then again in stage 2).
4. **The layer argument.** Is a second pass really needed? Could the parting itself leave a whole ring whole (dividing along a seam the merge would keep), or could the merge stage be run once after a records-free parting read? Say whether the fix is at the right layer.
5. **Overlap with an in-flight lane.** `heldrecords/spell-parting` re-keys the parting's own row from `RowCell::Result` into input cells through `spell`, and types the Boolean's rows Input|Tool only. This PR adds a re-read of `RowCell::Result` rows onto the kept face. Say whether that code becomes dead under spell-parting, or whether it conflicts with it. NOTE-level unless it is wrong today.
6. **Evidence.** The lane's hosted probe: fix 147e256 against base 35edaed, topo+sweep+editor-core ci at default ε and 1e-12, 11211/11211 both. The slow set over 15 parting modules: fix 126/127, the one red being pre-existing (`a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`). The base slow probe died on infrastructure; re-run the base side of the slow set (push to `heldrecords/review-output-merge-<6 hex>`) and confirm no built→refused. Run the 1e-6 row for the touched module.

Own `CARGO_TARGET_DIR` and scratch dir outside the checkout and outside any shared `/tmp` scratchpad. Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached. Probe commits go to `heldrecords/review-output-merge-<6 hex>`, never to the PR branch. No model names (commit trailers included); no email or personal identifier anywhere.

Report ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- each claim;
- findings as MAJOR/MINOR/NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section with sure/likely/unsure;
- the probe rows.
