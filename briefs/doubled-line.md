# Lane `heldrecords/doubled-line` — the doubled line's slit rows read their bodies' records

Row: `work/heldrecords/the-doubled-lines-slit-rows-read-tier-3-prime-without-their-bodies-records.md` (P1, E). Read it whole. Also read its sibling, closed by PR 8676: `the-notched-cone-fixture-holds-its-ruling-slit-unrecorded`. Its test diff (`crates/topo/tests/a_slit_tip_at_a_cone_apex_reads_its_full_turn.rs`, the `reads_the_slits_record` helper) is the pattern to follow.

Branch `heldrecords/doubled-line` off `origin/main`; PR base `main`.

Owed:
1. First read `slit_body(..).records()`: does the split's result hold the keel's edge–edge record, and what does it cite? If it does NOT, stop and report. That would be a door gap, not a test gap.
2. The split row reads tier 3′ against its side's `records()`. The two reverted rows carry the slit's record across the graft: the test re-keys it, or `grafted_reverted_unrefused` gets a sibling that takes the finished body's records. The smallest honest change wins. If it touches `test_support`, say so: the review tier then becomes single STYLE on Opus. Each reverted row still refuses for the reason it names, the wedges' overlap, and not for a missing record. Quote the refusal before and after.
3. Exemption-off measurement: on a scratch commit (not pushed), drop `census.rs` `ee_collinear_lane`'s `(low,high)==(Shared,Shared) ||` term. The file's 13 rows all pass. Quote main+exemption-off and branch+exemption-off.
4. While the exemption is off, run the topo, sweep and editor-core ci profiles locally or by hosted probe on that scratch commit pushed to `heldrecords/doubled-line-exemption-off` (not for merge). List every other row that refuses `UnrecordedContact { EdgeEdgeOverlap }` because of the exemption. That list is the step-3 slate. Do not fix them; report them, with file:line, and file one row per class you find (`work.py new … --program heldrecords`).
5. Evidence: this file at default ε and 1e-12 against the merge base, and `gate ok`.
6. Report: head sha, the record `slit_body` holds, the before/after, the exemption-off slate, the rows filed, `gate ok`. Do not merge.

Review tier: orchestrator's read if the diff is test-only.

Standing rules: `briefs/common.md` on this branch.
