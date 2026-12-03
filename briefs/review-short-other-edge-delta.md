# EMBEDCORNER — delta review of PR 8062's fix pass (single review)

PR 8062, branch `embedcorner/short-other-edge`. The dual review read the
frozen head `b667d58cbb`; the fix pass ends at **frozen head
`a4e399dbdb`** (with a merge of main carrying PR 8056's `End`). Read the
two dual reviews — `review/short-other-edge.md` on
`origin/embedcorner/review-short-other-edge-a` (`8c2577f51c`) and on
`origin/embedcorner/review-short-other-edge-b` (`c2d5c5ed8d`) — the
orchestrator's adjudication (`work/embedcorner/log.md`, 2026-12-03
05:42Z), the PR body as it stands, and the delta
(`git diff b667d58cbb a4e399dbdb -- ':!work'`, minus main's merge: use
`git diff $(git merge-base a4e399dbdb origin/main)...a4e399dbdb` against
the pre-fix diff where that is clearer). Read
`docs/prompts/reviewer-style-lane.md`: its output section is owed.

Falsify each, by execution where you can; HOLDS / FALSIFIED / UNSURE:

1. **Each adjudicated item is done as claimed**, and nothing it changes
   weakens what the dual review found sound: the M6/M7/M9 account (B's
   parity reading chosen; A's seam probe has three uses at `F`) and the
   kept filters with their row; M10's new row reds under M10 on each
   line corner; row (d)'s added line; the rotted prose.
2. **The fixture fix at the source** (`quarter` and `ruling_corner` now
   place a line's far vertex at its span's end). It exposed
   `an_edge_in_reach_of_the_widened_corner_refuses` as refusing by
   accident; it is re-read as
   `a_widened_line_corner_reads_a_wall_clear_of_it_and_refuses_a_lone_vertex`,
   which now **reads** a wall. Check that this reading is sound (the wall
   outside `R` and the cell) and that no other row built on those
   fixtures changed meaning without being re-read — list every row whose
   assertion or verdict the fixture change moved.
3. **One spelling** — `walls_within` (both line corners, and the plane
   corner in its affine frame within `(x, (0, y.1))`), the plane corner
   reading reach through `corner_beside` (it now reads the cell's
   `Local` as well as the ball's; the PR says a ball-only walk is
   byte-identical), `alone` as `beside_of` with no far end — each
   computes what the code it replaced did, or the difference is argued
   and safe. A one-ulp wrong-side mutant in `walls_within` reds.
4. **The merge of main** re-expresses no `End` site wrongly (the
   `in_frame` move onto `ChartCurve`).
5. **What moved**: the tour walk's `cutaway_*` split rise (1079 → 1099,
   2173 → 2196) is main's, as the PR says (reproduce or check the
   ball-only walk claim); no verdict moved.
6. **CI** on `a4e399dbdb` (run 47050427226): kernel red only on
   `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`
   (tracked under `work/green/`); `off_axis_sphere_bodies_hold_within_a_small_walk`
   (slow set) red on main since PR 8050 per `work/embedchart/log.md`.

Mechanics as in `briefs/review-short-other-edge.md` (your own session,
probes on `embedcorner/review-short-other-edge-delta`, never merged; dev
profile for heavy crates; foreground rule). Report ≤100 lines: verdict
(APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS), per claim, findings
(MAJOR marked DEMONSTRATED or BY-INSPECTION), `## Style`. Commit as
`review/short-other-edge-delta.md` and push. Do not name your model.
