Designer A, corner fork, round 20 (d711e09b7; lane 4241a011d). Nothing run.

**1. What INNER buys: the cone top's one-ulp strip at the turn's outward end (sure, from round 12).**
- The case: in round 11's step 1, encl + SLACK2 with the window (0, …587) refused 28 of 30 cone-top legs. The strip lay between the ruling stored at 2π (…586) and the outward end …587, and the exact reach could not clip it.
- **Main passes it** only because main's reach reads `inward`. B measured in round 12 that putting main's reach back did not clear it on the prototype.
- **SHEETFIX does not touch it (likely).** That fix is about `sheets`' end fold at a pole, not the window's far end.
- So my prediction for S is that the 28 legs come back (likely): S is round 11's step-1 state plus SHEETFIX.
- **If S nonetheless holds every leg, land S** (sure that I would). It uses main's windows, needs neither INNER nor SEAMSTART, and is the smallest state. Both go out, filed.

**2. If INNER is needed: an end read where a line of the face is stored, applied only where a line sits at the end (likely).**
- **The principle, all fork long:** a window end must never lie inside a line's enclosure, because that leaves a cell holding the conceded width.
- **Each form so far breaks it somewhere:**
  - main's outward end (…587) puts the strip beyond the ruling at 2π;
  - INNER alone ends exactly on a seam stored an ulp short of 2π (the mirrored cone);
  - SEAMSTART moves windows that had no such problem (the torus), and costs the mirrored vertex.
- **The form I would build:** keep main's start and INNER's end, unless a line of the face on that axis reads "holds" three ways against a window end. Only then start the window at that line's near bound, and end at the near bound of its copy a turn on (SEAM3).
  - It is a three-way test, not a width test.
  - It should fire on the mirrored cone, whose seam at −1.96e-17 holds 0.
  - It should not fire on the torus, whose main window (π, 3π) has no line at its ends.
  - So it should take the four cone legs without the mirrored vertex (unsure until measured).
- **If the torus still refuses** whenever its window does start on its seam, trace the departure: a reader not joining the face's side of the shared edge across the identification. That would be a reader fix. It is not a reason to keep a window end inside a line.

**3. SEAM3:** it has no meaning without a window that starts at a line (sure). It is the far end of such a window. Under (2) it applies exactly where the start moves. If S lands, it is not needed at all.

**4. The two-poles pin: confirmed (sure).**
- It reads one turn wide wherever the window starts: `hi − lo` against `turns(1)`, three ways.
- An inner end (one ulp short) and an outward end (one ulp over) both read "holds".
- It goes red only if the window really stops covering a turn.

**For N:** compare it with (2). If B's narrowed seam start already fires only where a line holds a window end, it is the same rule.
