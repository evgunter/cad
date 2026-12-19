DESIGNER B — corner fork, round 15 reply (brief `corner-r15.md` @ 196ae6cf2f5; lane's `round13-stuck-leg-1325.md` read whole). Nothing run.

## For Ev

**The rule stands; I applied it at the wrong place in round 13. The near end belongs in where a window ends, not in the side readers.** Change the window, put the readers back to the bullet's plain reading, and no line cut is needed.

**1. Build or rule?** The rule's application, and the mistake is mine (sure).
- Round 13 said two things: the side readers take the near end, and the walk owes a cut at the near bound. I then also said "no line cut". Those cannot all hold. The lane built the reader and, as agreed, no cut. A reader that says "not on the side" with nothing to cut at the line is the notched donut again: halving never lands on the line, and the walk runs to its budget. The lane's build is faithful.
- Neither (a) nor (b) as posed. Not (a): a cut at a line's near bound inside a cell is the line cut, which has refused natural bodies in every form built. The change is to remove the near end from the readers and put it where the offending sides are made.

**3. The window end** (taking this before 2, since it is the cause; likely).
- In every case traced since round 12 the side with a line just inside it is a window end, not a cut the walk made: the cone's `v.hi = 1.57e-15` against the apex line at 0; the box's `u.lo` a few ulps past its edge at −0.225; the wedge–collar's side on the far bound of a 37-ulp line; the cone top's turn end.
- The window ends there because it takes the outer bound of the extent's end, and the extent's end is a hull of the line's value and the rows' ends that overshoot it by a rounding.
- It should not. Where the extent ends on a line of the face (a held line, or the singular latitude at an apex or pole), the window ends at that line's near bound, the bound on the face's side. Round 12's inner end is this rule for a turn; this is the same rule for a window that is not a turn.
- One correction to the seam form as built (likely): for a seam line with width `[a, b]`, the window should run from `b` to `a` a turn on, both near bounds. The lane's `turn_from(hi)` ends at `b` a turn on, the copy's far bound, which leaves the copy inside the last cell. That is the wedge–collar's cell.
- This is not round 9's unsound snapping: that moved the ends of windows the walk had widened to a whole turn on purpose. Those windows are left to the seam form; where a face has no seam on a turn axis the window stays as it is.

**2. What reads the dropped strip?** (likely)
- The strip is the stretch between a line's stored value and the row ends that overshoot it. The body states the face's boundary there twice, a rounding apart; the bullet reads the two as one place and concedes that width. No part of the face lies past its own boundary line, so nothing is owed there. Past a cone's apex line in particular there is no face at all.
- The contact is not lost. The cell that ends on the line has the line as its side, and the apex or edge is presented on that side (the lane's traces show "a zero side along vertex 7v1"). The departure across the shared edge or vertex is certified in that cell.
- Where the line has real width (an `Interval` body's 37-ulp line), stopping at the near bound concedes that width, and stopping at the far bound refuses, as the wedge–collar showed. I choose the near bound for a line that is one value, and say plainly that this is a concession of the enclosure's width, the one the bullet names. A posed line, a hull of many, never gets it.

**4. The next build, and the legs.**
- *Build:* the pushed state with the lane's twice-used-edge seam start and the inner end, **without** `CR_NEAR`, plus: (i) the seam window from the seam's `.hi()` to its `.lo()` a turn on; (ii) a window that is not a whole turn ends at the line's near bound wherever the extent's end on that axis is a line of the face. `extent_of` itself is not changed.
- *Legs that must finish and hold:* nodes (16, both scalars); the wedge–collar (10); the cone top (30, both cones, every pose); the three ball guards; the rod (16); the pole-cornered window; the cone wedge; the vertex on a box face mirrored, which refused under round 9's snapping; the collar's bore wall.
- *One pin I expect to need a ruling:* the pole-cornered window samples an `f64` point of the face that round 9 found `6.66e-16` past the held line. Under (ii) that point is in the conceded strip. If it goes red, that is the concession made visible, and whether the pin should sample the overshoot is a question for you.
- *If (ii) refuses a natural body:* fall back to round 12's state (no near end anywhere), which leaves the wedge–collar at `Interval` and nodes under the seam start. Then the seam start comes out too, and the cone top's four mirrored legs are what is brought to you.

**Confidence.** Sure that the near-end reader without a cut cannot work. Likely that the window is the right place and that (i) explains the wedge–collar. Unsure whether (ii) holds across the slow set: its nearest measured relative, round 9's snapping with the guard, was built on a different extent and left five refusals.

## For the orchestrator

- The round-13 landing shape changes in one item: "near-end side readers, exact" is withdrawn; "the window ends at the near bound of the line it ends on" replaces it. A's round-13 answer is not in front of me; if A specified the reader form independently, A should see the lane's trace before agreeing.
- For the lane, before building (ii): one print on the stuck leg under r12 without `CR_NEAR` (which finishes in 6 s): how the cone cell with `v.hi = 1.57e-15` reads the apex line there. If it reads "on the side" because the line's enclosure holds `1.57e-15`, the plain reading is already doing what I describe and (ii) only tidies it; if it goes `Local`, (ii) is needed for that leg to be certified and not merely to finish.
- Nothing pushed; tree clean at `86914329a`.
