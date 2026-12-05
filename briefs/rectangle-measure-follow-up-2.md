# Rectangle measurement, second pass: an addendum (one more arm, and a correction to your section 3)

From the TESSLANE orchestrator, 2026-12-05, after `rectangle-measure-follow-up.md`. Do this first where it is cheap; it bears on part 1.

## A. Ruled rectangles on the ruled walk

The first switch sends every rectangle to `Route::Trimmed(Trim::Structural)`, the chart lane's lattice arm. The chart lane has a second emitter, the ruled walk (`mesh::ruled_walk`, `Trim::Walked`), which today takes a cylinder or cone face with a split side. A bare ruled rectangle is that face with no side points. Add an arm to the switch: a cylinder or cone rectangle goes to `Trim::Walked` where `trimmed::walkable` admits it, and to the lattice arm otherwise.

Report, on the cone and cylinder rectangles of `mesh`, `sweep` and the tour, at the three δ: how many `walkable` declines and why (by cause); triangles against the curved lane (per face: equal or not, and the distribution where not); refusals; worst deviation over δ; time ratio; and the pins table again under this arm (which of the 34 fall away: the cone-strip counts, the two allocation aborts, `DevelopedMerge`).

Part 1 of the follow-up (cone rows off in the lattice arm) stands for population (a), the non-rectangular cone faces; for population (b) the walk arm above comes first, and rows-off on rectangles is the comparison beside it.

## B. Your section 3 counts, corrected

Checked here against `data/mesh-suite.jsonl.gz`: of the face rows the chart lane refuses, the curved lane refuses the same face on 47 of 48 `OuterOpen` rows and 24 of 30 `Gap` rows (`off.ok` false). So "curved meshed, chart did not" holds for one `OuterOpen` face (the strutted cap at 2δ), 6 `Gap` rows and 6 `TrimLoopOrientation` rows (`patch_memo::the_curved_lane_misses_...`), not for the rim-only caps. `analyse.py`'s section 3 should split on `off.ok`; regenerate the tables so the heading is true. Part 3 of the follow-up narrows to the faces the curved lane does mesh and the chart lane does not, plus one line each on what the curved lane's refusal is for the rest (`MeridianFreeCurvedFace`, `SingleColumnCurvedFace`, …).

## C. Two readings to confirm or refute (small)

- The 7 torus quarter-bands at 0.67: is the curved lane's nv 3 because its window, taken from inverted carrier points, lands just over π/2 at a π/4 step, where the stored lift's span is exactly π/2? Print the two spans on one such face.
- The thin lemon's census panic: are all the face's boundary points on one meridian, so that with no row no triangle has three distinct corners (the curved lane floors its rows at one in `meridian_rows`)? Print the face's boundary points in the chart and the lattice the chart lane laid.
