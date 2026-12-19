# PR 9607 (U15): confirming read of fix pass 2

You read on the frozen head `0208495e30` (three commits on `d13de378e8`). A merge of main on top (`70def9a087`, which resolves the slow-set filter in `.config/nextest.toml`) may land while you read. It doesn't disturb this read; don't review it.

The PR body's "Fix pass 2" section lists what changed, and items 8 and 11 of fix pass 1 are corrected in place.

Confirm or refute each of these by a run where one decides it:

1. **Both delta reads' fixtures are rows.** Each passes unmutated and is red under the `world-coordinates` switch at the least admitted ε.
   - The plane grazing the far wall: R2's MINOR 1, the tilted plane at 900–990 m.
   - The far folded strip: R1's MINOR 1, the plane z = 0.35 moved by (300.1, −520.7, 700.3).
   - The grazing row stops at its first failure, at 1.4e-12, so its 2e-12 case was not shown red. Run that case alone under the switch.
2. **Item 8's disclosure is now true.** The named hazard, in the lane's words: "a far plane that grazes the wall, or cuts a folded wall, refuses its tube in world coordinates at the least admitted ε."
3. **The slab cliff is off the midpoint** (now at 0.3). `r-slab-certain-inside` is red.
4. **The partner is checked at the doors.**
   - `Anchor::partner` checks by two-sum that the origin is exact, and panics otherwise.
   - The new row through four public doors, with the plane origin at x = −400.3, is red under `door-no-partner` and under each of the five per-door switches, at three ε.
   - Try a door the row does not reach.
5. **The keep probe sits at 1.05ε**, and `keep-1.1eps` is red. The three march unit rows take the run's band, so their three ε are real.
6. **Nothing newly refuses, and nothing at f64 holds a rounding bound** (geom-core README, "Float rounding"). Re-run your own battery of earlier reads on this head.
7. **The seven-row list has one home** (`tests/shared/tol.rs` `FAR_ROWS`), and topo's copy says where it comes from.

Point yourself at `docs/prompts/reviewer-style-lane.md` for the style questions, scoped to `d13de378e8..0208495e30`.

Write the report as `review/PR-9607/confirm-report.md` on your review branch: a verdict (APPROVE, APPROVE-WITH-FIXES, or NOT MERGEABLE), then MAJOR, MINOR and NIT. Don't name your model, and add no Co-Authored-By. Send the orchestrator the branch and sha.
