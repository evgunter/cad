# EMBEDCORNER: review of horn-one-end (PR 9069), single FULL

**What you review:** PR 9069, `embedcorner/horn-one-end`, at the **frozen head `2bf79fe077`** (code head `10a52e4626`). **Its base is EMBED's `embed/corner-order-up`, not main.** The diff is the PR's own; the base is EMBED's unit `work/embed/a-straight-angle-corner-of-one-face-is-read-one-order-up.md`, which reads a straight corner from the line at order two.
- The unit is `work/embedcorner/a-plane-horn-at-one-tied-end-is-read-from-its-line.md`.
  - `lens_leaves` and `lens_runs` read each tied end in reach: one end or two.
  - `present_plane_corner`, at the vertex V and at the line's far end V′, takes the other edge's side from tier 3's kept tie, read by `lens_leaves` from that end.
  - Every other corner goes to `leaves_line` as before.
- **The design behind it:** the line–arc junction fork, three designers agreeing in round 1. Their first reports are `reports/A.md`, `B.md` and `C.md` on `origin/embedcorner/design-line-arc-junction-reports`.
- **The briefs:** `briefs/horn-one-end.md` and `briefs/junction-stack-common.md` on `origin/embedcorner/briefs`. Treat them as hypotheses about the tree.
- **A sibling lane**, `embedcorner/corner-unshared`, stacks on the same base and edits `corner_of` and `reading_in`. It is not yours to review. This PR says it touched `corner_of` in one doc sentence only.

**Discipline:**
- `docs/prompts/reviewer-style-lane.md`, BY PATH. Read it in full; it is the standing second half of this review.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests. Launch any job over 600 s `setsid`-detached, record its PID, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the worktree, and a private scratch directory. The session scratchpad is shared.
- Commit under the session's default identity, with no Co-Authored-By trailer and no session URL. No email or personal identifier goes anywhere. Do not name your model.
- Write the report to `review/horn-one-end.md` on a branch `embedcorner/review-horn-one-end`. Push it and send the orchestrator the commit via send_message, with your verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT) and your MAJOR/MINOR/NOTE counts. End your turn there; do not poll on.

**Tier: single FULL review.** It adds a reading whose side must be taken from a kept fact before it cuts. A wrong side certifies a crossing body.

## Claims to falsify

Each claim needs a verdict of HOLDS or FALSIFIED, the evidence, and a confidence. Execute where you can: probes, mutants, rows. Reading alone is weaker evidence than a red row.

1. **Each new reading is sound: the side is taken from a kept fact before anything is cut.**
   - At V and at V′, the side `present_plane_corner` cuts by is the tie's, read by `lens_leaves`.
   - Check how the tie is found for the pair: `tied()`, both stored orders, and the edge identities. Can it pick up a tie of another edge at that vertex, or of the same edges at the other end?
   - Check what happens when the tie is kept but the cell's reach holds both ends, or neither.
   - Build a horn whose tie parts it off the face (the PR has `a_lens_whose_tie_parts_it_off_the_face_is_not_parted`) and one whose arc curves the other way. Check that each is read or refused rightly.
2. **`Tie::parting_dir` is the side needed on a plane face.** Its documentation says it is the whole parting, "never a horn's part of it in its face's plane". The PR argues that on a plane face both curvature vectors lie in the plane, so the whole parting is the horn's part.
   - Check that argument, including a face whose plane normal is reversed against the shell, and a mirrored body.
   - Check whether the doc on `parting_dir` should now say so.
3. **No verdict moves outside the named witnesses, or the moves are explained.**
   - The 16 named witnesses on `a_box_along_an_inflection_ruling` leave their Plane/Plane shared-line `Departure`. They refuse next on Cylinder/Plane pairs, the sibling unit's ground.
   - **24 further asks on that body moved**: each kept `Departure`, now at an edge on a Cylinder/Plane pair (`2v1/14v1 → 6v1/14v1` and five more pairs). Is each move the same mechanism as the named witnesses (a Plane/Plane exit now read, so the walk goes on to the next pair)? Or does any show the new reading cutting where it should not?
   - `at_rest` and `turned` are unchanged ask for ask. Check one of them yourself where you can.
4. **It composes with the base's reading without deciding a fact twice.**
   - The base's order-two arm reads only straight angles. The PR says a tied corner never reaches it.
   - Find a corner that both read, or one that falls between them and that neither reads.
5. **What was left out is the right line.**
   - `present_line_corner` is not touched: its `H` needs the straight side in a plane square to `n`, which on a curved chart is a parallel. That case is the curved-chart horn row.
   - `reading_in` is not edited.
   - Check that a curved chart cannot reach the new branch.
6. **The mutants.** Re-run at least "tie branch at V off" and "tie direction unread in `lens_parts`", singly, and confirm the rows named go red. Name any new branch the table misses.
7. **The base's reds are the base's.**
   - Four slow `injective::presentation_rows` fail at ε = 1e-6. The PR says each fails identically on the base's own `injective.rs`.
   - The endpoint census is red on the base: `injective.rs` reads 373/147 against a pin of 364/141, and `order_two.rs` has no roster line. The PR says it adds no read.
   - Check both claims. Both rows are filed on EMBED's slate.
