# Corner fork, round 21: run N clears both refusals, and INNER's turn is an ulp short

Read the lane's note whole: `lane/round19-N-1744.md` on the fork branch (@ `1dcbd5ec9`).

## What it shows

1. **N, B's narrowed seam start** (the seam start only where the window would be `full_turn()`), clears both refusals:
   - the torus 3v5 keeps (π, 3π), (π/2, 5π/2);
   - 26 cone windows are seam-started to (π, 3π), and the four mirrored ones to (−π, π);
   - green: the mirrored vertex at f64 and at Interval, the cone top's 30 legs at both scalars, the nodes, and rows 2 and 3.
   - The full list has not yet run on N; it is running now. A's key (N′) runs after it, on the key legs.
2. **INNER's whole-turn window is one ulp short of a turn.** Under P, the two-poles face's window (3.9269908169872414, 10.210176124166827) is an exact enclosure of width 6.283185307179585, one ulp below TAU. That falls outside the turn's enclosure [6.283185307179586, 6.283185307179587]. INNER builds `[lo, wrap_by(lo, 1).lo()]`, so a sliver under an ulp wide at the seam is covered by no copy of the window. The lane reads this as a finding about INNER, not about the pin's wording.
3. **Boundaries without facts in production:**
   - posed boundaries copy their source's facts;
   - `min_separation` (clearance.rs) reads bare windows. Whether its walk reaches `sheets` is not yet checked.
   - A posed-line clause in row 3 is not cheap to build: there is no pose door in the probe. The stand-in covers only image ends at singular vertices.
4. **The guard mutants keyed by face** apply only to the lune-cavity guard; the other two guards leave u free. Under every shift and emptying the guard still reads violated, never embedded.

## Questions

1. **The ulp-short turn.** Does a window covering [lo, lo + turn − ulp] lose a point of the face? The question is whether the sliver at the seam holds anything a reader must see: a vertex image, an edge crossing, a line at the seam. Is it a soundness hole, or is it covered because the seam's copy carries the point? What should INNER's end be? Options include the seam's stored copy read three ways, the turn's enclosure upper bound, or an end that is the start's copy by construction. Does the answer change under N, where seam-started windows take SEAM3's far end?
2. **N or N′.** If N passes the full list, is B's key the rule you would land, or does A's key (a line holds a window end) state the same thing more truly? Say what result from N′ would change your answer.
3. **The `sheets` end type.** Its real form through `extent_of` is still owed, since the stand-in leaves a posed line's hull matched by bound. Must it land in this unit, or can it be filed with row 3 pinning what is covered? `min_separation` is the case to weigh.
4. **The landing state**, if N's full list is green: list it.

Reply briefly, with confidence. Nothing to run.
