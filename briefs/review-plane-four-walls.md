# Review: PR 8776 (embedchart/plane-four-walls-land), frozen head 5eef85f980

Two reviewers, A and B. Your launch message says which you are. Discipline: `briefs/review-common.md`. Row: `work/embedchart/a-planes-four-walls-at-one-vertex-are-read-by-no-presentation.md`. Read the PR body whole.

The change: in a plane face pinched at a vertex V on its shared run, a straight wall ending at V beside the run is read by how it leaves V (`leaving_edge`, `beside_leave`), instead of being refused by `graph_beside`. `beside_wall` gains a 3-or-4-wall arm, and `unread_corners` gains `beside_read`. main was merged in (`98ddaa2650`), with a fix-up: `leaving_edge` takes `order_two` + `OnShared`, `beside_leave` passes `None`, and the `ts` was dropped from `Onward::slope`.

## A: soundness
- **The argument:** "the wall's height over the graph is zero at V, and its derivative has one strict sign over every column R holds". Is the strict sign decided soundly at `Interval`, including:
  - a wall nearly tangent to the run at V;
  - a wall whose column span reaches past R's end;
  - V at the end of the run (not interior)?
- **`line_advances`, one-run arm:** on the onward side the wall is read against `Onward::slope` of the next edge. Is that the right comparand when the next edge curves away within R? Try to build a body this reading certifies that crosses. Start from the flap row, and from the unit row's "line past V across the ellipse" case, and vary pose (mirrored, turned, off-grid).
- **The merge fix-up:** `beside_leave` passes `None` for `order_two`. Confirm a wall leaving at order two (tangent to the run at V) is refused, not certified. Construct one.
- **Mutants:** re-run the two in the PR body. Then name a guard no row distinguishes, and mutate it, for example:
  - the 3-or-4-wall count in `beside_wall`;
  - `beside_read`'s disjunct;
  - the split of beside walls into those ending at V and the rest.

## B: contract, couplings, evidence
- **EMBEDCORNER's code (`beside_wall`, `unread_corners`, `graph_read`'s walls-beside):** is the change truly additive? Verify the claim "no reading that chose an arm before chooses differently" by inspection, with file:line.
  - A vertex that goes from Structural to Local: does anything downstream (cusp/EMBEDGATE, separators/EMBEDSMOOTH) treat Structural specially, so that the retyping changes a verdict?
- **The evidence:**
  - the trace table;
  - the receipts;
  - the tour walk "no verdict moved" (re-run it if the build fits; otherwise spot-check two of the seven split-count changes);
  - the claim that the rims row never reaches `beside_leave`.
- **§5 sweep:** check the `corner_reach` → `corner_beside` → `walls_read` dismissal ("no witness reaches it"). Is there a cheap witness? If there is, say so; don't file.
- **Tracker:** the closed row, the embedcorner log line, the nextest slow-set line, lint.
- Style, per review-common.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/plane-four-walls-review-<a|b>`. Don't merge.
