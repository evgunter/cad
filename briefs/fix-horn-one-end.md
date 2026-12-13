# EMBEDCORNER: fix pass for horn-one-end (PR 9069)

The review of `2bf79fe077` is APPROVE-WITH-FIXES, with no MAJOR. Its report is `review/horn-one-end.md` on `origin/embedcorner/review-horn-one-end` (`51e32aba27`). Read it in full. Below is the orchestrator's adjudication.

`docs/prompts/implementer-discipline.md` still governs. Use foreground builds only, default identity, no trailers, and push after each step.

## TAKEN

1. **MINOR 1.** Add the reviewer's one-ended `lens_runs` row: the horn's rest swinging back through `R`, `hoop(0.1)` over `r = ((-0.2, 0.2), (-0.15, 0.05))`, which returns `None`. It reds M9.
2. **MINOR 2 + style 1.** Look the tie up once. Thread the tie that `tied()` finds into `lens_leaves`, rather than matching the pair again with `find_map`. Use one pair-matching spelling, shared with `tied_apart` if it fits. Add a row that reds "any tie at the vertex" (M10): a corner at a vertex holding a tie of another pair keeps its `leaves_line` reading.
3. **MINOR 3.** Fix the three docs that still name `leaves_line` as what reads `O`/`O′`: `corner_reach`, `far_corner` and `far_end`. Write down, once, why a far end in `R` is strictly off the line under `lens_leaves`: it is at least the arm away, where the bend has passed the band.
4. **Style 2.** Share the scaffolding of `plane_horn`, `plane_horn_far` and the plane lens fixture.
5. **Style 3.** Compute the in-plane normal `u_ref * bv[0] + v_ref * bv[1]` once in `present_plane_corner`.
6. **Style 4.** The `lens_*` names and doc headers now cover a horn. Rename them to what they read (a tied curve), or make the headers say both. Your call; say which in the PR body.
7. **Style 5.** The new `corner_of` sentence asserts an invariant no row holds. Pin it, or move the argument to the function that relies on it.
8. **Style 6.** In `plane_horn_far`, assert that the two circles meet at `P`, so a wrong digit reds the row for that reason.
9. **Style 7.** Add the honest opposite of the "tied away from the face" negative: an arc that bends away, with a tie that says so. It should refuse.
10. **NOTE 3.** Correct the PR body: the four ε rows are not slow, and the head count is 702.
11. **NOTE 4.** A same-ray corner with no tie is read by neither arm. Say so in the PR body, with why it is sound: it refuses, and loses no certificate it had.

## NOTED, no change

- NOTE 1 (`Tie`'s doc pointing at `lens_leaves`): optional.
- NOTE 2 (the unit file is on main, not in the tree): the row closes when the PR is retargeted to main.
- NOTE 5 (no measured body certifies through the reading yet), NOTE 6, and style 8 (the tie's direction is redundant on a line): recorded in the PR body for the curved-chart row.

## The sibling, PR 9076 (corner-unshared)

It also edits `present_plane_corner`: it gates the lens branch to `OnShared::Read` and matches the final zero on `c.on`. Its review is asked for the seam. Do not reconcile now. Both PRs stay stacked on `embed/corner-order-up` and are retargeted to main once EMBED's unit lands. The second to merge merges the first and reconciles.

## Then

Push, wait for `gate ok`, and report the new head with a line per item.
