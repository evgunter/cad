# Lane `heldrecords/output-merge` — the Boolean's parting leaves no mergeable pair at rest

Row: `work/heldrecords/a-boolean-parting-after-the-output-merge-leaves-a-mergeable-pair.md` (P1, M). Read it whole.

Branch `heldrecords/output-merge` off `origin/main`; PR base `main`.

**The finding.** `boolean/ops.rs` merges the output's coplanar faces in `finish_output` (`merge_coplanar_faces_unjoined`), then carries, then runs `slit::part_riders`. A parting that leaves planar faces mergeable is never offered to the merge, and tier 3 check 12 (`MergeableFacesAtRest`, Ev's PR 7891 ruling) refuses. Pinned by `a_pierce_held_in_a_curved_face`'s `unmerged` run set in `every_op`.

Owed:
1. **Confirm the cause first.** Name the edge each mergeable pair sits on and which stage made it (the parting's division, a carried edge, or something else). The row says "likely"; a wrong premise is a finding, so report it before fixing.
2. Fix at the layer the cause sits at. The row offers two shapes: merge after the parting, or the parting merges what it leaves mergeable with lineage for the faces it kills. Those are the filer's, not binding. Whichever you choose, say why it is the right layer, and keep each face's lineage honest: a merged face's records and carried rows still cite cells that exist. Check `records.rs`'s carry against the merged face.
3. Drop the `unmerged` run set; the two subtractions build at their closed forms with tiers 3 and 3′ at three ε, or refuse typed for a reason that is theirs.
4. **A parallel lane** (`heldrecords/rim-wrap`) works in `boolean/slit.rs` `part`/`part_riders` on a rim at a wrap edge. Announce yourself to it via the orchestrator if you need to change `slit.rs`. Prefer staying in `ops.rs` and the merge.
5. Evidence: the bar in `briefs/common.md` against the merge base (built→refused must be empty, or each one explained as a body that was wrong). Use hosted `probe.yml` for the topo, sweep and editor-core ci profile at default ε and 1e-12. You may push `heldrecords/output-merge-base` for a clean base.
6. Report: head sha, the confirmed cause, the fix's site, the per-test diff at both ε, `gate ok`. Do not merge.

Review tier: single FULL review (Opus 5.5; Fable is unavailable this sitting and the user asked for Opus throughout). The reason: it reorders the Boolean's output stages.

Standing rules: `briefs/common.md` on this branch.
