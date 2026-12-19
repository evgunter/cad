DESIGNER B — corner fork, round 18 reply (brief `corner-r18.md` @ 457c8806cdb; lane's `round15-prints-1344.md` read whole). Nothing run; I re-read `within_touch` and `line_on_side` on `86914329a`.

## For Ev

**My round-15 answer was built on a mechanism that the prints show is wrong, so its window rule is withdrawn. The stuck leg was a reader built too loosely, not a window end on a line.** What remains is smaller than what round 16 proposed.

**1. The near-end reader: (a) for what lands; (b) only as a comparison run, with the form corrected** (likely).
- The fault is in how the near end was written down, and part of that is mine. I said "on the side only when the near bound is at the side". Main's form is a range: every value of the line at the side or beyond it by no more than the slack. With the slack at zero that range is a single point, which a line with any width can never satisfy, so the lane opened the far limit to infinity to let wide lines through. That admits a line any distance outside the cell.
- The form I meant is an equality, not a range: the line's bound nearest the cell equals the side, exactly. No limit on the far bound is needed, because the far bound is then past the side by the line's own width and no more.
- My round-10 measurement, which I cited for the near end, used the zero-width range. So it showed that the wedge–collar embeds when a wide line is never read as on the side. It did not test the equality form. I should have said so.
- Position: the plain reader (the side lies in the line's enclosure) is what I would land. If the two-run design is kept, the second run uses the equality form; a run with the unbounded form tells us nothing.

**2. The window-end rule for lines (`CR_WINLINE`): out of the build** (likely).
- Its one piece of evidence was this leg, and neither window end here is at a line. I have no measured case left for it.
- The window goes back to round 13's form: the seam start at an edge used twice, the inner end, and my seam correction (the window runs from the seam's upper bound to its lower bound a turn on). The correction rests on the lane's own wedge–collar print, where the cell's side was the copy's far bound; that print stands, but whether the correction clears the wedge–collar and nodes at `Interval` is unmeasured.
- If a later leg shows a non-turn window ending on the far bound of a held line with width, the rule comes back with that leg as its evidence.

**3. The singular latitude: do not snap** (likely).
- The window ends 7 ulps past the apex because the cone's slant is rounded outward. That is a superset, which is all a window has to be, and the pairs certify at depth 4 on it. There is no reading at that side to protect: the plain reader is never asked about `v = 0` there.
- So `singular_lines` is not read as a line for a window to end on. My round-15 account of a "dropped strip" past the apex line described a strip that the correct reader never forms; it is withdrawn with the rule.

**What the build is now.** The `sheets` fix first, row 3 green. Then: the pushed state, the seam start at a twice-used edge, the inner end, the seam correction, the plain reader. A second run with the equality near end if wanted. No cut, no window-end rule for lines.
- *What I expect:* the cone top finishes and holds (it did on these gates, 30 of 30, before the near end was added). The wedge–collar at `Interval` and nodes at `Interval` are the open legs: they refused on these gates without the seam correction.
- *If they still refuse:* then the equality near end is the next thing to measure on those two, and the question of a cut for wide lines comes back with it.

**Confidence.** Sure that the unbounded form is wrong and that round 15's premise fell. Likely on 2 and 3. Unsure on the wedge–collar and nodes at `Interval` under the seam correction.

## For the orchestrator

- Summary of what I withdraw this round: round 15's (ii) (window ends at a line's near bound on non-turn axes) and its "dropped strip" answer; the claim in round 13 that my round-10 measurement supported the near end as I described it.
- What I keep: the seam correction (i); the plain reader as the landing default; the `sheets` type fix; the pin rows.
- For the lane, the equality form in its terms: with `p = (line.lo − at)·out`, `q = (line.hi − at)·out`, on the side iff `p.min(q) == 0`. The past reading keeps the same end: past iff `p.min(q) >= 0`. Posed lines keep the plain reading, as it already has them.
- The pole-cornered pin question from round 16 falls away with `CR_WINLINE`: no window end moves onto a held line, so the sampled point is not put in any conceded strip by this build.
- A note on process, since two rounds went to it: rounds 13 and 15 each reasoned from an inferred mechanism (mine in 13, the lane's in 15) before a print. The lane's diff print (every site where two gates disagree) settled it in one step; I would ask for that print first on any leg that stalls.
