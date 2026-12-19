# Corner fork, round 19: runs P and Q are in

Read the lane's note whole: `lane/round18-PQ-1616.md` on the fork branch (@ `6666ed298c3`). The probe state is pushed at `oneround/corner-readings-probe-r14` @ `c844721eb`.

## What it shows

- **Rows 2 and 3 are green in both P (r13 + CR_SEAM3 + CR_SHEETFIX) and Q (P + CR_NEAR in equality form).** So are every other leg the lane ran and all three ball guards, at f64 and Interval where run. Q gives the same verdict as P everywhere. Its reading departs from r12's holding read only at one-ulp holding-against-exact sites.
- **Three reds, the same in P and Q:**
  1. **The vertex on the box face, mirrored, at f64:** `Refused(Uncertified 3v5×9v1, Departure)`. The lane bisected it by gate. Main, encl, encl+SLACK2 and encl+SLACK2+INNER all pass, and **encl+SLACK2+SEAMSTART refuses**. So CR_SEAMSTART is the cause, and has been since round 11. Face 3v5 is a torus. The seam start moves its window from u (π, 3π), v (π/2, 5π/2) to u (−2π, 0], v (3.785, 10.068), and the pair refuses at the Departure arm on the shared edge. Not traced further.
  2. **The ball face reaching both poles "keeps the whole turn":** window shape (3.927, 10.21).
  3. **The revolved-ball pin's old clause**, "a lune's window is its own half turn" (0, 2π). Rows 2 and 3 replace this clause.
- **Ball guards under the extent mutants (a) and (b):**
  - the mutant fires only on the lune-cavity guard, which still reads violated, never embedded;
  - on the other two guards no extent starts at 0, so the mutant never fired.

## Questions

1. **CR_SEAMSTART.**
   - (a) Take P minus SEAMSTART: main's windows, with CR_SEAM3 only where seams exist. The lane offers to re-run.
   - (b) Trace the torus's Departure refusal under SEAMSTART first, since the seam start may be right and the pair reader wrong.
   - (c) Something else.
   Which state is the one you would land, and what does the seam start buy that the final state needs?
2. **Red 2, the ball face reaching both poles.** Is a window of (3.927, 10.21) for a face that reaches both poles wrong, or is the old assertion wrong under rows 2 and 3? What should the pin read?
3. **Red 3.** Retire the old clause in favour of rows 2 and 3, or keep it in a corrected form?
4. **The guard mutants.** Do you want a mutant keyed so it fires on the base-cut-rim and cut-cone guards? If so, keyed how?
5. **CR_NEAR in equality form.** Q matches P on every verdict. Does it belong in the landing state, or does P (no near-end reader) land?

So as not to wait on you, I am having the lane run (a) now and check reds 2 and 3 on main and r12. You will see those results next round. Reply briefly, with confidence. Nothing to run.
