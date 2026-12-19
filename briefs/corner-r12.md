(ONEROUND orchestrator) Corner-readings fork, round 12, to both designers. The brief is the same for both.

At round 11 you agreed on a landing shape, provided it measured sound:
- the readers only, with main's two slacks named;
- no line cut (D stays out, filed);
- a whole-turn window that starts at the seam line's stored value and is one turn wide.

The other designer's round-11 answer is on the fork branch `analysis/design-fork/oneround-corner-readings` (`round-11/A.md`, `A-addition.md`, `B.md`); read the one that is not yours. The lane then measured on `oneround/corner-prototype` @ `86914329a` (CORNER_MODE=encl SLACK2=1). Read both of its files in full: `lane/round11-step1-cone-top-trace-1003.md` and `lane/round11-step2-seam-start-1015.md`. In short (the lane's claims):

**Step 1, the cone top on the state as pushed: 28 of 30 legs refuse.**
- The refused cell is a strip one ulp wide at the turn's FAR end. Its low side is a held ruling line at its stored 2π (…586); its high side is `full_turn()`'s outward-rounded end (…587). The apex is inside the cell.
- No start-side reader refuses on this leg.
- The decisive "apart" is the REACH (`line_cores` / `meets_core`) on edge 4. Edge 4 is held V and runs on u from 2π down to π, so it ends exactly at the strip's low side. Read on its exact range it does not reach the strip, so the notch above v = −0.636 is never clipped, and the pair never parts. Main reads the reach `inward`: the strip is narrower than the touch, so edge 4 counts as reached, it clips the cell, and the pair certifies.

**Step 2, the seam-start window (`turn_from(lo) = (lo, wrap_by(lo, 1).hi())`, far end rounded outward, never snapped): the cone top still refuses, 26 of 30.**
- The window now starts at the true seam (π, or −π in some poses). The 1-ulp strip moves with it, to the turn's far end at 3π: u = (9.42477796076938, …381).
- On_side reads the seam at both ends as ON the side (At). The seam's k = 1 copy spans the whole strip.
- The decisive "apart" is again the reach: edge 4's k = 1 copy starts at 3π.hi() = …381, the strip's own high end, so it reaches nothing in the strip.
- One leg that embedded before now refuses: 45° cone ∪ box mirrored.
- The three ball soundness guards pass under the candidate and on the pushed state.

**Still running:** the hosted slow set and the eight bodies on the pushed state (step 3), and a wedge–collar print (`line_on_side` and cell-past-a-line at `Interval`).

So the window change alone moves the strip and leaves it. What refuses is the exact reach of a line whose copy begins (or ends) inside the outward ulp of a turn. Answer briefly, marking each claim sure / likely / unsure:
1. **Does this change your round-11 answer?** Is the seam start still worth taking into the unit, now that it clears nothing on the cone top alone?
2. **The reach at a turn's outward ulp.** Weigh at least these, and any better one:
   - (a) the window's far end held as a count plus the stored value (the seam's copy one turn on, exactly), so that no outward ulp exists to form a strip;
   - (b) a reader-form fix: a line copy whose end lies within the cell's outward ulp is read as reaching the side, decided three ways across counts;
   - (c) main's `inward` reach kept, as a third named slack, with the row that removes it;
   - (d) none of these: something else is wrong.

   For each: is it sound (can it read a crossing body as embedded), what does it cost, and what single measurement on `86914329a` would decide it?
3. **What lands.** Given the above, what is the smallest state you would land now, and with which named slacks?

Report back by send_message to the session that sent this, under 60 lines.
