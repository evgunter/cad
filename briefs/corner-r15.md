# Corner fork, round 15: the near end stops the turned cone top's leg finishing

Read the lane's report whole: `lane/round13-stuck-leg-1325.md` on `analysis/design-fork/oneround-corner-readings` (0632b068d0f). It reports four things.

- **The bisection.** The leg "45° cone, cone ∪ box, turned" finishes in 6 s under r12 (SEAMSTART + INNER) and under r12 + CR_SEAM2. It does not finish in 600 s once CR_NEAR is added. CR_NEAR alone is the cause.
- **The trace.** There is no loop: every (faces, cell) key is entered once. The fold is level-synchronous and blows up instead, at 43k pairs in 300 s, with depth climbing to 52 and the 65,536 budget reached at about 460 s.
  - Faces: cone 4v5 against box 9v1 and 10v1.
  - The cone cell's v is (−1.7e-4, 1.57e-15]. The apex line v = 0 lies a few ulps inside the side v.hi, which is the window end.
  - The box cell's u.lo is the window end just past −0.225. The box edge u = −0.225 lies a few ulps inside it.
- **The mechanism.** Under the near end, a line a few ulps inside a side reads as not on the side, so the pair splits.
  - The split halves the strip. It keeps the half that holds the line, so the strip narrows toward the line (2.76e-3 → 8.6e-5) and never separates.
  - The cell is also cut along u, the whole cone turn, so the pair count roughly doubles per level.
  - The walk therefore runs to the budget, not to a floor and not to a Local reading.
- **The round-13 risk, realised.** B's round-13 risk was that the near end makes more cuts at `Interval`, each leaving a strip the width of the line, and "such a strip is the line and should not be presented at all."

## Questions

1. **Is this the build or the rule?** Round 13's rule says the walk owes a cut at the line's near bound, and that the strip between the bounds is the line and is not presented. The lane's build appears to bisect instead of cutting at the near bound. Is the fix (a) to make CR_NEAR's split a cut at the near bound that drops the line's strip, or (b) to change the rule? If (b), how?
2. **What happens to the dropped strip?** If the strip is not presented, what reads the contact there? The apex line and the box edge across it are exactly where the cone touches the box. Say what certifies the pair along that strip, so the verdict there is not silently lost.
3. **The window end.** In both cells the line sits a few ulps inside a side that is the window end, so the side is not a cut the walk made. Does round 13's whole-turn and inner-end form put the window end there, and should it? On the cone, v.hi = 1.57e-15 against an apex at 0.
4. **What the lane builds next, and which legs prove it.** The nodes legs, the wedge–collar, the cone top at both scalars and both turnings, the ball guards, the rod and the pole-cornered window must all finish and hold.

Reply in the usual form: For Ev, then For the orchestrator, with a confidence on each answer. Nothing to run. Read whatever code you need on `86914329a` and main.
