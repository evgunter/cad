# Delta review: PR 8476 (`heldrecords/held-tangency`), frozen head `599fbec6a`, base `main` — single FULL review, delta since the reviewed head `2ca5ebca3`

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- `briefs/review-held-tangency.md` on this branch: the first review's brief. Its report was delivered; you do not have it. Its findings, as the orchestrator acted on them:
  - the census's at-rest reach was a design fork. Ev ruled it in `[ev]` PR 8582, merged: "a touch is read over its faces' meet, a coincidence over their union (topo README, tier 3′)". Read that PR's diff.
  - The door's use of the union extent beyond the meet is out of this PR's scope. It is filed as a P1 row on the branch: `work/heldrecords/a-glued-tangency-is-decided-and-consumed-over-both-faces-union-at-the-door.md`.
- The rows `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md` (its dated sections) and that new P1 row.

Review `git diff 2ca5ebca3 599fbec6a`, setting the merges of main aside (`git diff 2ca5ebca3^..` is not the delta; read the PR's own commits since 2ca5ebca3: `git log --no-merges 2ca5ebca3..599fbec6a`). Also read the PR body.

**What the delta claims:**
1. The census reads a face pair's touch once, over the two faces' meet (`boolean::tangent_pair_at_rest`, `common_reach` = `ExtentBall::of_cover_from(meet, meet-box centre)`). The read-across-both-then-retry is gone. A face with no cover is NotCertifiable/Unread; an escalation refuses. `coaxial_circle` and `crossed_at_rest` take the meet. The door passes `None` → `pair_extent`, unchanged.
2. The ball sits about the meet box's centre, not `Cover::meet`'s own ball: at Interval the meet ball holds both candidate centres where it cannot order two equal radii, which redded `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval`.
3. A κ in the band escalates, never apart. Skew walls are a closed form, read as crossing or apart (contradicted). The small-angle skew row scales its angles with the band.
4. `ConsumedExtent`'s doc and the README's "Where the code stands" sentence state which extent each verdict reads, matching PR 8582's ruling.

**Claims to falsify:**
1. **Faithful to PR 8582.** The census reads a touch over the meet and a coincidence over the union: confirm against the code, verdict by verdict (line, circle, crossed, skew point, lies-in-face). Is any verdict still read over the union or over both faces?
2. **The meet ball is sound** at both scalars. Every point the two faces share lies in it, and it is never larger than either face's ball. Build a pose where the meet box is long and thin, and one where the covers meet only at a corner; neither confirms a FALSE record.
3. **No escalation is masked.** With the retry gone, no InBand read turns into a decided verdict anywhere. Check the κ-in-band escalation and the small-angle skew scaling at φ→0 and at the band's edge.
4. **The glue is unchanged.** No Boolean verdict moved (the door passes None).
5. **Pins can fail.** Revert the meet reach (back to both faces' union) and see the 298-plate row and the meet-only rows go red. Revert the band-scaled skew angles and see their row go red.
6. **Evidence.** The lane's hosted probes (head vs `heldrecords/held-tangency-base-2` = merge base `c0254472c`): topo + editor-core with the slow set, and sweep on ci, both at default ε. Re-derive the built↔refused diff yourself from the runs (`gh api .../actions/runs?branch=...`) or re-run them. Run the 1e-12 row for the touched topo census files and sweep's `a_record_no_lane_reads`. The lane calls `square_search::the_square_wall_arm_agrees_with_the_traced_section` flaky: check its history.

Own `CARGO_TARGET_DIR` and scratch dir outside the checkout and outside any shared `/tmp` scratchpad. Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached. Probe commits go to `heldrecords/review-held-tangency-<6 hex>`, never to the PR branch. No experiment row; no model names (commit trailers included); no email or personal identifier anywhere.

Report ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. The report gives:
- a verdict: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- each claim;
- findings as MAJOR/MINOR/NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section with sure/likely/unsure;
- the probe rows.
