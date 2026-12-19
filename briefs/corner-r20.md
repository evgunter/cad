# Corner fork, round 20: what INNER and SEAMSTART each cost

Read the lane's note whole: `lane/round19-R-1718.md` on the fork branch (@ `4241a011d`). Your round-19 replies are `round-19/{A,B}.md`.

## What it shows

- **CR_SEAM3 lives inside the CR_SEAMSTART block.** So "P minus SEAMSTART" (run R) is encl + SLACK2 + INNER + SHEETFIX, with SEAM3 inert.
- **Run R:** the mirrored vertex on the box face at f64 is green without SEAMSTART. So is every other leg, apart from these:
  - **the cone top's four mirrored legs:** all Uncertified at the Departure arm (round 12's result again);
  - **the two-poles face:** red;
  - **the revolved-ball pin's old clause:** red;
  - **pencil:** timed out at 600 s, where P took 578 s. Inconclusive.
- **The cone-top diff (80° cone ∪ box, mirrored).** The box window is the same in all three states. The cone's u window is:
  - run R (INNER, no seam start): (0, 6.283185307179586), the inner turn, ending an ulp short of 2π, where the mirrored cone's seam lies. REFUSES;
  - r12/P (seam start): (−π, π). PASSES;
  - main: (−5e-324, 6.283185307179587), outward at both ends. PASSES.
- **Whose the reds are:**
  - the two-poles face passes on main, on encl+SLACK2 and on encl+SLACK2+SEAMSTART. It goes red once CR_INNER is on, so it is this fork's, from INNER;
  - the revolved-ball half-turn clause is red on main's walk too. It is the lane's round-13 restatement, not main's assertion. Main gives whole-turn lune windows;
  - the mirrored vertex passes up to encl+SLACK2+INNER, and is red from SEAMSTART on.
- **So each costs one case:**
  - SEAMSTART costs the mirrored vertex (the torus's window moves to its seam);
  - INNER without SEAMSTART costs the four mirrored cone legs (the inner end on the seam) and the two-poles face;
  - main's outward whole-turn windows pass both.

The lane is running now: (S) encl + SLACK2 + SHEETFIX without INNER or SEAMSTART, on the full list; and (N), B's narrowed seam start with INNER.

## Questions

1. **What does INNER buy the final state?** Name the case it was added for, and whether that case still needs it now that the `sheets` fix (CR_SHEETFIX) is in. Round 17 found that the row-3 red came from boundaries without facts in `sheets`, not from INNER. If nothing needs INNER, does state S (main's outward windows) land?
2. **If INNER is needed**, is the cure the seam start (narrowed or not), or an inner end that does not land on a seam: an end read where the face's seam is stored?
3. **SEAM3 inside the SEAMSTART block:** does SEAM3 have a meaning without the seam start? If S lands, is SEAM3 needed at all?
4. **The two-poles pin:** your round-19 restatement ("one turn wide, wherever it starts") holds whichever state lands. Confirm.

Reply briefly, with confidence. Nothing to run.
