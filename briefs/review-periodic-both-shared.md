# Review: PR 8747 (embedchart/periodic-both-shared), frozen head d7f8e343b2

Two reviewers, A and B. Your launch message says which you are. Discipline: `briefs/review-common.md`. Row: `work/embedchart/a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run.md`. Read the PR body whole.

The change: on a cylinder, a both-shared corner of two conic arcs, lean undecided, with the other arc under a turn (`cylinder_run`), is read as one run through V (`Reading::Curve`). It is admitted in `reading_in`'s both-shared arm and in `graph_read`'s `runs_on`. `curve_onward` is unchanged in code, but its `apart` premise is extended. This was ruled a local reading (EMBEDCHART's ground). It couples EMBEDCORNER's typing (Structural → presented or Local at such a V) and EMBEDSMOOTH's graph separators, which are now offered cylinder runs.

## A: soundness
- **The `apart` argument:** "a conic on a cylinder meets each ruling once, so u is monotone; under a turn each run reaches under a turn of u; v not periodic". Is the first claim true for every conic carrier the cylinder can hold?
  - Check a ruling line as a degenerate conic.
  - Check an ellipse tangent to a ruling.
  - Check a conic that only touches a ruling.
  - Is "under a turn" decided soundly at Interval, near exactly one turn?
- **The run's reach through V** after the `turns_to` shift. Try to build a body this reading certifies that crosses: two faces on one side, or a cusp at V tangent to a ruling. Re-run the PR's crossing body, and try your own variants near the seam, including mirrored and turned poses.
- **The mutants:** re-run at least the conic-scope and `under_a_turn` ones. Is there a guard no row distinguishes? Name it and run a mutant on it.
- **The cusp row's note:** at a vertex flat in v, a Local from the v-column masked the u-column's Structural. Is that masking itself a soundness hazard elsewhere? Trace the column merge.

## B: contract, couplings, evidence
- **EMBEDCORNER's `beside_curve` / `unread_corners` and EMBEDSMOOTH's separators.** Does anything there read a both-shared `Reading::Curve` as non-periodic? The lane's list of "chart-agnostic" readers: `present_curved`, `graph_pieces`, `graph_run`, `unsigned_against`, `corner_read`, `unread_corners`. Verify it by inspection, with file:line.
- **The evidence:**
  - the census table: re-run the pencil before and after if the build fits;
  - the claim "nothing moved from Crosses / pinned refusal except the pencil";
  - the joint four-walls measurement on `embedchart/periodic-both-shared-measure-pfw-after`;
  - the byte-identical tour walk.
- **The slow-set move:** the crossing body is now outside per-PR CI. Is the guarantee it pins covered anywhere per-PR, by a unit row?
- **Tracker:**
  - the row re-titled to its torus residue;
  - the new P3 row (one-shared arm);
  - EMBEDCONE's section, and the EMBEDSMOOTH, EMBEDCORNER and CHARTTAIL notes;
  - the charttail seed claim: does `0x71c5ed4f0dc0a150` reproduce on main?
  - lint.
- Style questions, per review-common.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/periodic-both-shared-review-<a|b>`. Don't merge.
