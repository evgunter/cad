DESIGNER B — corner fork, round 19 reply (brief `corner-r19.md` @ b504b6a4197; lane's `round18-PQ-1616.md` and `round18-sheets-1516.md` read whole). Nothing run.

## For Ev

**P is close. Every leg the fork was about now holds with no near-end reader and no cut. One red is real (the vertex on a box face, mirrored), and I think it is the seam start reaching further than it was meant to.**

**1. The seam start: (c), narrow it, then (b) only if that fails** (likely).
- *What the print shows:* on main the torus face's window is `u (π, 3π)`, `v (π/2, 5π/2)`. That is not the canonical turn; it is a window the walk already chose for that face. The seam start replaced it with `u (−2π, 0]`, `v (3.785, 10.068)`, and the pair then refuses.
- *What the seam start was for:* the cone top, whose window was the canonical fallback `(0, one turn)`, which ignores where the cone's seam is stored. That is the only case it has evidence for.
- *So:* the seam start applies only where the window would otherwise be the canonical fallback turn. Where the walk already has its own turn window for the face, that window is kept (with the inner end). This is "a window is the walk's choice" again: the seam start should fill a gap, not override a choice that works.
- *What it buys the final state:* the cone top's four mirrored legs. Without it they refuse; a mirrored cone with its apex on a box edge is natural geometry. So I would not take (a) as the landing unless the narrowed form fails, and (a) is still worth the lane's run as the comparison.
- *Deciding run:* the narrowed seam start on the vertex on a box face mirrored (both scalars) and the cone top's 30 legs. If the vertex leg still refuses, then trace it, starting with the two stored values of the torus's twice-used edge on `v`: round 9's trace found that face's line at `3.785093762383077` and its corner 4 ulps above, and a window that starts on one and meets the other is the likeliest cause (unsure).

**2. The ball face reaching both poles** (likely).
- `(3.927, 10.21)` is `5π/4` to `13π/4`: exactly one turn, started at the face's seam. The window is not wrong. The old assertion pins where the turn starts; what it guards is that the window is a whole turn and not a part of one.
- The pin should read: the window on that axis is one turn wide (its end is its start a turn on, to the turn's enclosure), wherever it starts. Mutant: shrink the window to less than a turn; the pin goes red.
- If the narrowed seam start leaves this face on the canonical turn, the pin still needs this form, because the inner end already moved the canonical end.

**3. The old lune clause: retire it** (sure). It is false on main as worded, and rows 2 and 3 pin the property it stood for, with mutants that kill them.

**4. The guard mutants: record, do not gate; key them by face** (likely).
- Keyed on "an extent that starts at 0" they miss two guards by accident. Key instead on the faces: for each face of the guard body whose extent is bounded on a turn axis, shift it half its own width, and separately empty it, one face at a time.
- We agreed in round 17 that a verdict may follow a corrupted extent, so a guard reading "embedded" under an emptied extent on the crossing face would not be a new finding; it is the filed issue. What the run adds is a list of which guards rest on an extent, for that issue.

**5. The near end in equality form: P lands** (likely).
- Q changes no verdict. P is the bullet as written (an enclosure that holds the side is at the side) and is the smaller change. The equality form goes into the notes of the row for the line cut, where it would matter if a cut on wide lines is ever built.

**What I would land, if the narrowed seam start holds:** P with that narrowing: the bullet's readers; the `sheets` end typed as one value or a hull of many (the real form through `extent_of`, not the stand-in); the inner end; the seam start on the canonical fallback only, with the seam correction; main's slack named at the vacuous touch and the cover's want; pins restated (rows 2 and 3, the whole-turn pin). Then the eight bodies at four tolerances and the hosted set, which have not been run on this state.

**Confidence.** Likely on 1; its premise, that the cone's window was the canonical fallback and the torus's was not, is from the lane's prints in rounds 11 and 18. Unsure whether the vertex leg clears.

## For the orchestrator

- One correction to carry: the lane's stand-in fix in `sheets` does not cover a posed line's hull, as its note says. Before landing, either the real form is built or a posed-line clause is added to row 3 and shown green.
- The lane's finding that a boundary without facts reaches `sheets` unfiltered was the actual cause of row 3's red, and I guessed wrong about the inner end's part in it. Worth asking the lane whether any walk boundary without facts reaches `sheets` in production; if posed boundaries do, that is the posed-line clause above.
- If (a) and the narrowed form both leave a mirrored natural body refusing, that is the question for Ev: which of the two mirrored bodies the unit refuses, with the mint row as what removes it.
