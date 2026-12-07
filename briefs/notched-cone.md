# Lane `heldrecords/notched-cone` — the hand-built notched cone records its own slit

Row: `work/heldrecords/the-notched-cone-fixture-holds-its-ruling-slit-unrecorded.md` (P1, M). Read it whole, plus its ref `the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record` (closed by PR 8628) and that row's dated sections.

Branch `heldrecords/notched-cone` off `origin/main`; PR base `main`.

**Why now.** HELDRECORDS step 3 (`work/heldrecords/plan.md`) removes the census's shared-bounds exemption (`crates/topo/src/census.rs` `ee_collinear_lane`). Four rows in `crates/topo/tests/a_slit_tip_at_a_cone_apex_reads_its_full_turn.rs` would then turn red, and the red would be the fixture's (it holds an unrecorded slit), not the code under test's.

Owed:
1. `notched_cone` records its ruling slit: an edge–edge record of the two coincident line edges, cited by a decision row the fixture can honestly claim (say which, and why it is honest for a hand-built body). The body is finished through the door that takes records, not `topo::test_support::finished` with none. If no test-support door takes records, add the smallest one, test-support only, and say so. Do not change non-test code for the fixture: if the only honest route needs kernel API, stop and report.
2. Its rows read their bodies' records: the fixture row, the two splits, and the Boolean row (`a_boolean_through_the_apex_at_the_slits_tip_builds`). Say which records each result holds, and that each comes from the operand's record (carried) rather than a fresh mint.
3. **The exemption-off measurement**, which is the point: on a scratch commit (do not push it to the PR branch), disable `ee_collinear_lane` and run this file. All four rows build. Quote the before (main + exemption off: `UnrecordedContact { EdgeEdgeOverlap }`) and the after.
4. Evidence: the bar in `briefs/common.md`, i.e. this file at default ε and 1e-12 against the merge base, plus `gate ok`. A test-only change needs no slow-set probe unless you touch test-support used elsewhere: then probe topo's ci profile against a `heldrecords/notched-cone-base` ref.
5. Report: head sha, the record and its citing row, the exemption-off before/after, `gate ok`. Do not merge.

Review tier: orchestrator's read if the diff is test-only; single FULL review if it touches anything under `crates/*/src` (including `test_support`).

Standing rules: `briefs/common.md` on this branch.
