# EMBEDCORNER: horns-tip-to-tip (implementer brief, 2026-12-19)

- **Branch:** `embedcorner/horns-tip-to-tip`, from `origin/main` (`89ff4c4324` or later; PRs 9512, 9513, 9515, 9516 and 9520 are in).
- **Common terms:** `briefs/duet-common.md` is binding. Lane name `horns-tip-to-tip`.
- **Review tier: DUAL, letter M.** A reading that parts two horns certifies the pair.
- **Sibling:** lane `horn-far-corner` works at the same time in `present_plane_corner`'s cut (`injective.rs`). Keep your change out of that cut; if you must touch it, say so in your report and keep it small.

**Unit:** `work/embedcorner/two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted.md` (P0, M). Read it whole. Two coplanar plane faces whose horns meet tip to tip at a vertex they share alone (a bar's face cut by a pipe tangent to the bar's sides) are not parted; the pair refuses `Departure` at that vertex.

**Witnesses:**
- On main, no gate: `sweep`'s body row `a_bar_tangent_to_a_pipe_is_read_at_its_horns` (from PR 9516) pins the whole body refusing and `refused == 2` (`10v3 × 16v1` at `14v1`, `14v1 × 15v1` at `18v1`). This is the row that moves when you fix the exit: make it assert the pairs `Embedded` and the body embedded in every pose at both scalars, or pin what still refuses at its named exit with the reason.
- Gate-only: `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms` (pipe ∪ bar), measured on a MEASUREMENT ONLY merge with `origin/embedgate/main-into-gate-1217` (or the gate's tip if it merges), `--profile ci`. Say what it does after your fix.

**Trace first** (the row names two things not yet traced): which reading, if any, parts two horns meeting tip to tip at a vertex shared alone (`tied_side`, `tied_parted`); and why `10v3`'s corner at `16v1` (the arc arriving) is refused `Structural(Vertices([16v1]))` while its mirror at `14v1` (the arc leaving) is presented. Say whether this is form 2 of the parked `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`. Then fix where the defect starts. If the trace shows the pair is not owed a certificate at this depth, the fix is a refusal with its own named reason, argued.

**Guards to pin:** every guard your soundness argument names, each with a mutant and a red `topo` row. A `topo` unit row of the two-horns-tip-to-tip shape is owed so the reading is pinned on main without the sweep body.

**Report:** open a PR against `main` (title in plain words, body per `docs/prompts/implementer-discipline.md`, with the mutant table, the trace, and what each witness does), push, poll until `gate ok` concludes, run the conic-centre census, and end with: the PR number and head, `gate ok`'s result, the claims a reviewer should try to falsify (numbered), and the files you changed. Do not merge.
