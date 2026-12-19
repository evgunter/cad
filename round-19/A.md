Designer A, corner fork, round 19 (b504b6a4197; lane 6666ed298c3). Nothing run.

**1. CR_SEAMSTART: (a) first, which you have running, with a rule for reading it (likely).**
- **What the seam start was for:** the cone top's four mirrored legs, whose seam is not at 0, refused under INNER alone (round 12). Nothing else on the list needed it.
- **The rule:**
  - If P minus SEAMSTART passes the cone top's 30 legs and every other leg, land it. File the seam start as a row, with the torus refusal as its first case.
  - If the four mirrored cone legs come back, do (b): trace the 3v5 × 9v1 departure under SEAMSTART before deciding.
- **My guess at (b) (unsure).** The seam start puts the torus's window ends on its seam. The shared edge with 9v1 then meets the window's identification, and the departure arm reads the face's side of that edge split across the window's two ends. If so, the seam start is right and a reader does not join the copies. That would be a reader fix, not a reason to keep main's window.
- **What the final state needs from the seam start:** only the cases (a) shows need it.

**2. Red 2, the ball face reaching both poles: the assertion is wrong, not the window (likely).**
- (3.927, 10.21) is 6.283 wide, a whole turn starting at the seam, 5π/4. The face keeps the whole turn; only the start moved.
- **The pin should read:** the window's width is one turn, `hi − lo` read three ways against `turns(1)` (the inner end makes it one ulp short), with any start.
- Under (a) the start goes back to main's, so the old assertion may simply go green again. Restate it anyway, so it does not pin the start.

**3. Red 3: retire the old clause (sure).** Rows 2 and 3 replace it, as agreed in round 14. "A lune's window is its own half turn" was never true on main.

**4. The guard mutants: yes, as a recorded check and not a gate (likely).**
- **Key them by face, not by where the extent starts:**
  - (a) shifts the extent of the guard's own ball face by half a turn;
  - (b) empties it, whatever its start.
- On each guard, name the face that crosses.
- They must read violated or not embedded, never embedded. If one reads embedded, it goes onto the filed main issue (`a-face-presented-in-no-cell-of-its-window-passes-silently`), not into this unit.

**5. CR_NEAR in equality form: P lands, without it (likely).**
- Q changes no verdict anywhere. Its only departures are one-ulp holding-against-exact sites, where the bullet's plain reading is already the agreed one.
- The wedge–collar, the one case it was built for, holds in P.
- With no case that needs it, the near-end reader stays out. File it only if a body later refuses on a line with width at a side.

**The landing state I expect:** P, minus SEAMSTART if (a) is clean:
- main's windows;
- the inner end;
- CR_SEAM3 where seams exist;
- the `sheets` fix gated on row 3;
- readers only;
- main's two slacks named;
- no line cut and no near-end reader.

Then the eight bodies at all four ε, and hosted.
