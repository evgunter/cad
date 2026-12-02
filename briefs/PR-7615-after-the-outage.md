# PR 7615: after the outage

Confirm receipt in one line. Your last turn ended on a usage limit at 23:57 UTC on 2026-11-23, in the middle of the fix pass; it is 2026-12-02. Your container has very likely been rebuilt from the branch (`1cfa09180c`), so anything you had not pushed is gone. **First thing: say what survived** (`git status`, `git log -3`, `git stash list`), and what of the 27-item list you had done locally.

## What is unchanged

- The fix list (`briefs/PR-7615-fix-list.md` at `704d867a95`), 27 items, and the second ruling on item 1 (`briefs/PR-7615-major-1-ruling-2.md` at `1bf3362f6a`): both stand as written. Read both again from the branch if a compaction took them.
- Both reviews are delivered, so the head is no longer frozen for them: commit and push as you go. The delta is read on the final head.

## What changed while we were away

- **Main moved 5,245 commits** (to `cff2be1fe6`), 54 of them under `crates/mesh/src`: the LATHE program (the pole-side rule and `repeat_columns`; a cone's gaps graded in the trimmed lane; `gap_bound` reading the turn from `Period::angle`), WALKS (fixtures through the fixture door; the surface slot), ORBIT (the iso-rectangle lane and the cut-in pip). A test merge of main into your branch conflicts in `crates/mesh/src/chords.rs`, `crates/mesh/src/trimmed.rs`, `crates/mesh/tests/d9_mesh_goldens.rs`, `reach_probes.rs`, `route_rows.rs`, `winding_rows.rs`, `crates/viewer/tests/review_pick_r2.rs` and one `work/tesslane` file.
- **PR 7573** (the join's split) pushed its fix pass at `c58b8f5294`: the split's point is the foot of the side's straight midpoint, the census gained the pair trigger, the fold cure is unchanged (its fold read is now `validate::wound_against` at `validate::centroid`, same reading). It is in delta review and its implementer is merging main on top now. It is not merged.

## The order I want

1. **Merge main now**, as one merge commit, before the fix pass: the fix pass restructures `trimmed.rs` and `curved.rs` (item 17, one home for the correction), and it is cheaper to do that on main's present text than to carry it across the conflict. Resolve by meaning: main's rows keep main's intent and yours keep yours. Run `python3 scripts/work.py incoming --base origin/main --program tesslane` first.
2. **Measure before repairing.** With the merge compiled, `mesh` whole with the slow set at ε 1e-9: every red row listed as (a) main's own (red on `origin/main` too: show it), (b) a pin of yours main's change moved (re-pin with a base run on `origin/main`), or (c) a real interaction between sizing at δ or the correction and main's change. Send me the (c) list BEFORE repairing any of it. Main's pole-side rule and cone gaps change the first guess on exactly the faces your correction fires on, so re-take the rounds per chart and the rate with the same face counts; if the rate is far from the 2.8% both reviews measured, stop and tell me.
3. **Then the fix list**, items 2 to 27, with the second ruling for item 1.
4. **Push as you go; report when the list is done**: head; the merge's conflicts and how each was resolved; the (a) / (b) / (c) lists; per item what was done; what ran on which tree (the whole pre-push list on the pushed tree, after the last commit); the corrected PR body in full.
5. **The integration with PR 7573 comes after that**, when its merge of main is pushed: you merge `tesslane/join-split` and read what the fix list's last section names (the five folds, the rounds per chart, the two `bisector_nodes` oracle rows with a per-triangle distance first, `spheres_crossing…`, the crossing-rods cell). I will send its head.

If the session cannot go on (context or usage), say so at once with what is committed and pushed, so a fresh lane can take it from the branch.
