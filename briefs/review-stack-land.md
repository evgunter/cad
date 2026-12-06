# Review: PR 7481 (`heldrecords/split-on`, carrying PR 7421 `heldrecords/split-keys`), frozen head `391449769d` (code head `4b1d4bd536`), base `main` — single FULL review

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The lane's brief, `briefs/stack-land.md` on `origin/heldrecords/briefs`, and `briefs/review-split-on.md`, `briefs/review-split-keys.md` (the earlier reviews of this stack; their verdicts are in `work/heldrecords/log.md`, grep `7421` / `7481`).
- PR 7481's body, above all its "Landing on main" section. PR 7421's body.
- `crates/topo/README.md` tier 3 / 3′, and the census's shared-bounds exemption `ee_collinear_lane` (`crates/topo/src/census.rs`).

The stack was reviewed MERGEABLE on old heads. Since then it has merged a far-moved main (the carry, the records type, the census), threaded a Lies margin, and fixed an editor-core move. **Review what changed since the last reviewed heads**, in full: every conflict resolution against main, and every new commit. For the parts that only rebased, read just enough to see they did not change meaning.

Diffs: `git diff origin/main...391449769d`. For the delta, diff each PR's last reviewed head (from the log) against its current head, after taking out main's movement (e.g. `git diff <old-head> <merge-of-old-head-and-main>` vs the current head).

**Claims to falsify:**
1. **The conflict resolutions are faithful to both sides.** For each conflicted hunk the PR body lists, read what main did there and check that main's behaviour survives. Above all, check the carry, the records type, `ConsumedExtent`/`pair_extent`, and the census. Name any hunk where main's side was dropped or weakened.
2. **The Lies margin threading.** Is the margin the reader reports the one main's design uses (fork `briefs/fork-lies-margin.md`; its ruling is in the log)? Is a curved edge's margin sound (the worse end, or a true bound), never sampled?
3. **The editor-core fix** (in crates other programs own, TALLY's `eval/measure.rs` and ATREST's `checks/at_rest.rs`):
   - `gap` plane × line edge = `max(|s|,|e|)` over the line's two ends. Is that sound for a straight edge at every scalar (f64 and Interval)? Is the arm reached only for line edges?
   - `Saying::zeros` reading a line edge by its two ends.
   - The split now mints 3 rows (two tip vertices plus the tip line). Is the third row real, and does the edge–edge record of the line's two copies cite it?
   - Do the crossing notes in `work/atrest/log.md` and `work/tally/log.md` say what changed?
4. **The keel pins, the check-12 and wrap-edge moves, seams**: does each moved verdict have a stated reason and a pin that fails without it?
5. **Pins can fail.** Revert the measure arm and the `zeros` change one at a time; see `atrest_operation_rows_quiet` and `a_tool_plane_reads_a_line_edge_by_its_farther_end` go red.
6. **Evidence.** The lane's hosted probes are listed below. Re-run topo + editor-core + sweep yourself only where something looks off; dispatch `probe.yml` rather than run slow sets locally. Run a 1e-12 row on the touched topo/editor-core files, which the lane did not run.
   - head 574141a69c: 47673098229 (topo + editor-core, slow), 47672369096 (sweep, ci)
   - main 728efbc064: 47673100371 and 47672374110
   - head 4b1d4bd536: 47683346315 (editor-core, slow)
   The four inherited `gate ok` reds (window oracle, square-wall fuzzer, `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`, `pi_seam…::a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`) are annotated, not blocking. Confirm each one is red on main too.

Own `CARGO_TARGET_DIR` outside the checkout. Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached. Probe commits go to `heldrecords/review-stack-land-<6 hex>`, never to the PR branches. No experiment row; no model names (commit trailers included); no email or personal identifier anywhere.

Report ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. The report gives:
- a verdict: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- each claim;
- findings as MAJOR/MINOR/NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section with sure/likely/unsure, naming the questions exercised;
- the probe rows.
