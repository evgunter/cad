# EMBEDCORNER: review of corner-unshared (PR 9076), single FULL

**What you review:** PR 9076, `embedcorner/corner-unshared`, at the **frozen head `0897c2c449`**. **Its base is EMBED's `embed/corner-order-up`, not main.** The diff is the PR's own. The base is EMBED's unit `work/embed/a-straight-angle-corner-of-one-face-is-read-one-order-up.md`, which reads a straight corner from the line at order two.

**The unit:** `work/embedcorner/a-plane-corner-is-read-whatever-the-pair-shares.md`. A plane's line corner is read from the line at a vertex shared alone, and with nothing shared (new `OnShared::Nothing`).
- The region is the base's order-two line reading, unchanged.
- The share names only the zero: `Side` when the line is shared, `Point` or `Through(v)` when the vertex is shared alone, none when nothing is shared.
- At an unshared corner the first-order quadrant is asked first. The line reading is taken only where the quadrant is `Local` or absent, and only where the line reads.

**Background and briefs:**
- The design is the line–arc junction fork, three designers agreeing in round 1: `reports/A.md`, `B.md` and `C.md` on `origin/embedcorner/design-line-arc-junction-reports`.
- The briefs are `briefs/corner-unshared.md` and `briefs/junction-stack-common.md` on `origin/embedcorner/briefs`. Treat them as hypotheses about the tree.

**A coupled sibling: PR 9069 (`embedcorner/horn-one-end`).** It stacks on the same base, and it is not yours to review.
- In `present_plane_corner` this PR gates the `chord_on`/lens branch to `OnShared::Read`, and replaces the final zero with a match on `c.on`.
- 9069 adds a horn reading there: at the vertex and the line's far end, it takes the other edge's side from tier 3's kept tie, through `lens_leaves`.
- Claim 5 asks about the seam between the two.

**Discipline:**
- `docs/prompts/reviewer-style-lane.md`, BY PATH. Read it in full; it is the standing second half of this review.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests. Launch any job over 600 s `setsid`-detached, record its PID, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the worktree, and a private scratch directory. The session scratchpad is shared.
- Commit under the session's default identity, with no Co-Authored-By trailer and no session URL. No email or personal identifier goes anywhere. Do not name your model.
- Write the report to `review/corner-unshared.md` on a branch `embedcorner/review-corner-unshared`. Push it and send the orchestrator the commit via send_message, with your verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT) and your MAJOR/MINOR/NOTE counts. End your turn there; do not poll on.

**Tier: single FULL review.** It adds readings whose side must be decided before they cut. A wrong side certifies a crossing body.

## Claims to falsify

Each claim needs a verdict of HOLDS or FALSIFIED, the evidence, and a confidence. Execute where you can: probes, mutants, rows. Reading alone is weaker evidence than a red row.

1. **Each new reading is sound: the side is decided before anything is cut.**
   - At a vertex shared alone, and with nothing shared, the region is the base's order-two line reading.
   - Check that the reading is valid when the line is not shared with the partner. The base built it for a shared line: does anything in it assume that the partner's face holds the line, or that the line's far side is the partner's?
   - Check the zero each share names. Build a cell where the vertex is shared but sits outside the cell, or inside it, or on its side. Build one where nothing is shared and a partner face crosses the line.
2. **The quadrant is asked first, and the line reading only fills a `Local` or missing quadrant.**
   - Find a corner where the quadrant decides and the line reading would have answered differently.
   - Find one where the quadrant refuses (not `Local`) and the line reading is taken anyway. The PR's mutant M11 ("line refusal taken where no quadrant") reds nothing and is "type only, Local both ways". Is that a real gap?
3. **No verdict moves, and the readings are reached.** The gate log shows none of the 1,371 asks across the four witnesses changing verdict or pair. The reach counters show the new readings taken thousands of times on the inflection ruling and on `join2_r1`.
   - Is an unchanged verdict plausible for a reading reached that often?
   - Forms 2/3 are now presented but still not parted (`Departure@vertex`). Is "presented, not parted" what the design fork expected, or does it show the reading is too loose to part anything?
   - Re-run one witness yourself where you can.
4. **The unpinned mutants.**
   - M6 (the plane lens at every share) and M7 (`Point(XLo)`) red nothing: there is no fixture for either, and no mirrored fixture.
   - Can you build the rows that red them? A mirrored corner is the obvious first try.
   - Say whether either branch is reachable.
5. **The seam with PR 9069.**
   - This PR gates the lens branch to `OnShared::Read`. 9069 adds a tie-driven horn reading at a vertex shared alone and at the line's far end.
   - Read both diffs against the base. After both merge, does a tied horn at a vertex shared alone take 9069's side, or this PR's line reading, or both?
   - Is a fact decided twice, or does a case fall between them?
   - Say which merge order is safe, and what the second to merge must change.
6. **Row 1's closure.** `work/embedcorner/a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path.md` is closed because its witnesses refuse on neither base nor head. Check that this is true, and that closing it on the stacked branch is right.
7. **The rows filed and pruned.**
   - Filed on EMBEDCHART: `a-curved-charts-line-corner-the-pair-does-not-share-the-line-of-is-read-by-no-line-reading.md`.
   - Pruned: a fired trigger in EMBEDWALK's `the-inflection-ruling-box-refuses-budget-on-26-asks-untraced.md`.
   - Check that each says what is true.
8. **The base's reds are the base's.** These are said to fail identically without this diff:
   - four 1e-6 presentation rows;
   - the endpoint census at 373/147;
   - seven topo lib rows: `every_withdrawn_tolerance_stays_withdrawn`, `the_square_wall_arm_agrees_with_the_traced_section`, `a_fan_mev_rebases_…`, `no_source_file_folds_the_bit_by_hand`, `the_public_surface_door_is_read_only_outside_the_crate`, `production_reads_an_edges_curve_only_through_the_view` and `no_file_outside_the_mint_pins_a_chart_branch`.

   Spot-check at least two of the topo lib rows on the base.
