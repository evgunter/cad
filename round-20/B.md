DESIGNER B — corner fork, round 20 reply (brief `corner-r20.md` @ d711e09b7; lane's `round19-R-1718.md` read whole). Nothing run.

## For Ev

**The inner end is still needed, state S should not land, and the narrowed seam start (the lane's run N) is the state to watch.**

**1. What the inner end buys** (sure on the case, likely that S fails).
- It was added for the cone top. On the readers-only state with the two slacks, which is S without the `sheets` fix, the cone top refused 28 of 30 legs: I measured that in round 10 and the lane in round 11. The lane traced it to a strip one ulp wide between a line stored at 2π and the turn's outward-rounded end. The inner end removes the strip; with it the count fell to 4.
- The `sheets` fix does not touch that. It concerns a pole's end folded into an extent's end where a boundary carries no facts; in the walk the facts are attached, and the cone top's refusal was never in `sheets`.
- "Main passes" in the lane's table is main with its slack at every site, not S. So I expect S to refuse the cone top in 28 legs. If the lane's S run shows otherwise, I am wrong about this and S becomes the candidate, since it is the smallest state.

**2. The cure is the seam start, narrowed** (likely).
- The lane's window diff says why the four mirrored legs fail under the inner end alone: the window is `(0, one turn)`, and the mirrored cone's seam is stored a rounding below 0. The canonical turn starts in the wrong place for that face; the inner end then puts its far end on the seam's copy while its start misses the seam. A window that starts at the seam, `(−π, π)` here, passes.
- An inner end "read where the seam is stored" is the seam start by another name: once the end is the seam's copy, the start has to be the seam.
- The narrowing is what keeps the torus: the seam start replaces only the canonical fallback turn, not a turn window the walk already chose for the face. The lane's bisect fits: the mirrored vertex is green up to the inner end and red only once the seam start moves the torus's own window.
- If N holds both the mirrored vertex and the cone top's 30 legs, that is the landing state. If it does not, the choice between refusing a mirrored torus body and four mirrored cone legs is yours, and I would bring it with the mint row as what removes either.

**3. The seam correction without the seam start: no meaning** (sure). It says where a seam-started window ends. With no seam start there is no such window. If S landed it would not be needed; under N it stays inside the seam start, as built.

**4. The two-poles pin: confirmed** (likely). "One turn wide, wherever it starts" holds on all three: main's window (a step below 0 to the turn's outer bound), the inner end's (0 to the turn's inner bound), and a seam-started one. In each, the start moved a turn on, as an enclosure, holds the end. The mutant, a window narrower than a turn, fails on all three.

**Two smaller points.**
- The revolved-ball half-turn clause is the round-13 restatement I got wrong, not main's assertion; it is retired, as agreed.
- The pencil timed out at 600 s where P took 578 s. That is the limit, not a finding. It needs one run with a longer limit on whichever state is the candidate before the hosted set.

**Confidence.** Sure the inner end has a measured case. Likely that N is the landing state; it has not reported.

## For the orchestrator

- For the lane's N run, the legs that decide it: the vertex on a box face mirrored at `f64`; the cone top's 30; the two-poles face with the restated pin; the pencil with a longer limit. Then the rest of P's list, the eight bodies at four tolerances, and hosted.
- For N's gate, in the lane's terms: the seam start (with the seam correction and the inner end) applies where the window would have been `full_turn()`; any other whole-turn window from `window_of` keeps its own start and takes the inner end only. If the lane finds the torus's main window `(π, 3π)` also came from `full_turn()` by another route, tell me, because then my narrowing does not separate the two bodies and I need a different key.
- Still owed before landing, from round 19: the real form of the `sheets` end type through `extent_of`, or a posed-line clause on row 3 shown green.
