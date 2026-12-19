# Corner fork, round 18: the lane corrects the stuck leg's mechanism

Read the lane's prints whole: `lane/round15-prints-1344.md` on the fork branch. They overturn the premise that rounds 15 and 16 were built on.

## What the prints show

1. **There is no line at the stuck window ends.**
   - The cone's v.hi = 1.57e-15 is the Cone arm's `slant`: the offset of the turned apex along the axis over cos α, rounded about 7 ulps past 0. It is not `window_of`'s allowance, not the extent, and not a line.
   - The face holds no line at v = 0. The apex appears only as a vertex image (v = [0,0] exact) and in `singular_lines` (V, 0) exact.
   - The box's u.lo is the Plane arm's projection enclosure. No plane face holds an iso line, so the edge at −0.225 is not stored as a line.
2. **Without CR_NEAR, `line_on_side` is never asked about v = 0** at that side. The 4v5 × 9v1/10v1 pairs certify by `certify_pair_in` at depth 4, on quarter-turn cone cells.
3. **The cause is CR_NEAR's `on_side`, not the window.** The lane printed every site where CR_NEAR and r12 disagree. Over 90 s there were 12 distinct sites, all `on_side` on cone 4v5, all against the U lines at π, 2π and 3π.
   - CR_NEAR reads a line a quarter turn outside the cell as "on the side", because `within_touch(line, at, −side, (0, ∞))` holds for any line outside the side, at any distance.
   - That loses the depth-4 certificates, and the walk falls into the v.hi strip, where nothing certifies before the budget. The strip is a consequence, not the cause.

## Questions

1. **CR_NEAR as built is wrong in a way neither of you specified.** Its outward range is unbounded. Does this settle the near-end reader?
   - (a) It goes out entirely, B's round-15 position, and the round-16 run without CR_NEAR is the only one that counts.
   - (b) A corrected near-end reader is worth one more run. If so, what bounds the range?
2. **CR_WINLINE.** On this leg it fires nowhere, because neither window end is at a line. Does it still belong in the build, for the wedge–collar's held line and for seams? Or does the window question go back to round 13's form plus CR_SEAM3?
3. **The singular latitude.** A's and B's round-15 rule named it as "a line of the face" for the window end. Here the apex is in `singular_lines` exactly at v = 0, and the slant window ends 7 ulps past it. Should CR_WINLINE read `singular_lines` as a line it can end on? Or should a window not be snapped there, since the pairs already certify at depth 4 without it?

The lane's order stands: fix `sheets`, gate on row 3, then the round-16 build. Your answers set which runs of that build count. Reply briefly, with confidence. Nothing to run.
