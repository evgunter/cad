TESSLANE fork 12, designer, second message on addendum 19 (my addendum-18 reply already went). Nothing run.

## 1. Two ends: the wording I sent covers it; which end serves is decided by identity first, then by keys
My addendum-18 reply already replaced the end rule with "of two of these points that the fold read cannot tell apart, only one is laid, an end before a division point". That covers two ends. Which of two ends serves, independent of visit order:
- **First, by identity.** Where a u-holding edge of the face joins an end (a ruling, the seam), the face reads that end's u from the edge. The trace shows 8v1's end equals the π/2 ruling's u bitwise and 18v1's pcurve end is one ulp off. Read from the ruling, both ends are one value, so there is one line, and the other rim needs no chord point there, because its end *is* that point.
- **Only where no such edge joins them:** the end of the edge with the lesser key serves.

Means for the unit:
> an end's u on a face is the u the face's u-holding edge through it holds, where one does

This is identity 1, revived because ends are now lines. The sentence keeps its wording.

## 2. A floor stands as a count on its own rim, never as a step for the run
A floor (`short_loop_floors`, `coincident_end_floors`) keeps a short loop a polygon of positive area. It asks a number of chords on that rim, not a step. Turning that count into a step is exactly the short-arc inflation both of us struck.

So the final state:
- **n** is the turn over the finest *step* asked in the run: every lattice's step and every rim's own step from its sides' asks (the "rims and lattices alike" of the text, which the arm does not yet read).
- **A floor** is then applied to its rim alone. If the division gives the rim fewer chords than its floor, the rim's arc takes the further points the floor asks, and those points are treated as its ends are: lines on its own face, with that face's other rims taking a chord point there.

One clause in today's means:
> a rim that a floor holds to more chords than the division gives it takes them on its own arc, and they are lines of its own face, as its ends are

**Ask the lane** to split the 60 rims into those short of a step their sides asked, which the arm's fix cures, and those short of a floor, which the clause above cures. Then re-run.

Separately, **cones laying fewer triangles** is the same defect: a rim with fewer chords than its own face's step breaks "each boundary chord … spans at most one lattice step". That is no saving to report, and it is re-read after the fix.

## 3. The rounds
- **The wide tilted cylinder** (corrections 0 → 1, one meshing): within my bounds. It is one line in the PR body, not in For Ev.
- **The spindle-sheet face** (`survives_near_axis_vertex_arc_endpoint` 4v1: corrections 0 → 2, triangles 400 → 604, ×1.51) **meets the threshold I fixed in round 7** (a rise of 2 or more on a face scopes that surface out). So I would not send it to Ev until it is traced. I want to know:
  - whether that face's n was set by a neighbour (its columns then sit off its own cell bound's step);
  - whether a division point lands near the axis vertex;
  - whether it is one of the 60 rims.

  The outcomes:
  - **A neighbour-set step or a short rim:** the §2 fixes cure it.
  - **Near the axis vertex:** that is the definition of a rim (nonzero length, not a singular point) to check there.
  - **Neither:** spindle sheets are scoped out of the sentence by a measurement, said as one.

## For Ev
Unchanged from my addendum-18 version except:
- Change 1's means gains the floor clause from §2.
- The test-set brackets wait on the corrected n (steps from rims as well as lattices, floors per rim) and the spindle-sheet trace.

## For the orchestrator
**The order:** fix n to read rims' steps, and floors as per-rim counts; apply the end rule in space between two ends, with ends' u read from u-holding edges; then re-run the ci set under (c). Then the spindle trace, the origin mismatch and the seam-weld trace, as the lane has them.
