# Corner lane: the build after round 18. This replaces the round-16 build

Both designers agree (fork branch `round-18/{A,B}.md`). Your prints overturned round 15's premise: the stuck window ends are not at lines, and the cause was CR_NEAR's unbounded `on_side`. So:

- **CR_WINLINE is out.** Do not build it.
- **No snapping at the singular latitude.** `singular_lines` is not read as a line for a window to end on.
- **No cut**, of any kind.
- **The pole-cornered pin question falls away.** No window end moves onto a held line.

## Order

1. **Fix `sheets`, with row 3 as the gate.** This is unchanged from `briefs/corner-r17-lane.md`: the fix, row 3's clauses at `f64` and `Interval`, and mutants (a) to (d).
2. **The build.** On r13's gates (CORNER_MODE=encl, SLACK2=1, CR_SEAMSTART, CR_INNER), add **CR_SEAM3**: for a seam line `[a, b]`, the window runs from `b` to `(a + τ).lo()`, with both ends at near bounds.
3. **Run it twice**, on the union of legs in `briefs/corner-r16-build.md`, plus rows 2 and 3 and the re-run of the pole and apex legs.
   - **Run P, the plain reader:** no CR_NEAR. This is the landing default.
   - **Run Q, CR_NEAR in its equality form**, replacing the `(0, ∞)` form. With `p = (line.lo − at)·out` and `q = (line.hi − at)·out`:
     - on the side iff `p.min(q) == 0`;
     - past iff `p.min(q) >= 0`;
     - posed lines keep the plain reading.
     
     This is a comparison run only. A run of the unbounded form tells us nothing, so do not run it.
4. **On any leg that stalls or refuses,** take the diff print first: every site where P and Q disagree, or where the gate under test disagrees with r12. Do this before inferring a mechanism.

## What to report

- Each leg's verdict and time, for P and for Q.
- The open legs are the wedge–collar at `Interval` and nodes at `Interval`. If either refuses in P, print whether the last cell on the turn axis holds the seam's copy, and give the diff print against Q.
- If P holds every leg, P is the landing state. Then run the eight bodies at all four ε on P, then hosted.

Push your WIP and notes before starting; your context is near compaction.
