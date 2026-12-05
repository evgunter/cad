(projected-spline-trims implementer) THE HOSTED SEED: IT IS (b), ON THE SPHERE'S AXIS LEVER NEAR THE POLE. STOPPED FOR A RULING (one constant). Also received: the pin of arc 58 as a deterministic test with the arc written out (implementer-discipline §8); it goes in with the fix.

HEAD NOW: 24cb41990c5a, pushed (the stop hook requires it at every stop; clippy, run-gates.sh exit 0, lint and slow-set selftest ran on it first). It carries: the tube halving as ruled with its two rows; the bracket-mid gate fix (both sites on `geom::bracket_mid` / `geom::mid_param`); item 10's row. KNOWN RED ON IT: the turn-spread row still allows 1.5 and will red on hosted at some seeds until this ruling lands. Not yet done: everything listed at the end.

1. REPRODUCED. Seed 0x252538271401c727, arc 58: a small circle of the unit sphere (4 spans of 87.5°) passing 0.0018 from the pole axis; true azimuth speed 567. The bound is SOUND at all 24 turns (bound/true 1.46 to 2.51); it reads 827.7 at one turn and 1422.1 at another, spread 1.718. Not the tube lever.

2. THE MECHANISM (measured, not guessed). The halving cap. At depth 6 a part is at best 1/64 of a knot span (0.024 rad here), an order wider than the arc's distance from the axis, so the capped parts beside the closest approach are read "as they stand" and how loose they read depends on where the mint's breaks and the halvings fall relative to it, which moves with the turn. My 1.285 "at 6 and 8" was one seed's 400 arcs, none of which passed this close.

3. SURVEY, 300 seeds of the row as pushed (120,000 arcs at 24 turns) and of the tube row (180,000 meridian arcs at 24 placings), nothing under the true speed anywhere:
   - cylinder: spread 1.306 at most.
   - torus tube (as built): spread 1.497 at most, bound/true 1.582 at most. The 1.7 holds at every seed drawn.
   - sphere, by the arc's least distance d from the pole axis (unit sphere): d ≥ 0.03 (58,193 arcs): 1.381 at most. 0.01 ≤ d < 0.03 (1,213): 1.797. 0.001 ≤ d < 0.01 (546): 182.8. 1e-4 ≤ d < 1e-3 (47): 106.
   So the cure as ruled is turn-free only down to about 0.03 of a radius from a pole.

4. WHAT A DEEPER CAP DOES (a switch, 60 seeds, 24,000 arcs; not built):
   | depth | sphere d<1e-3 | 1e-3..1e-2 | 1e-2..3e-2 | d≥3e-2 | cylinder | row wall clock |
   | 6 | 1.338 | 3.788 | 1.384 | 1.332 | 1.304 | 5.6 s |
   | 12 | 1.198 | 1.251 | 1.255 | 1.332 | 1.304 | 5.3 s |
   | 20, 30, 40 | 1.198 | 1.251 | 1.255 | 1.332 | 1.304 | 5.3 s |
   (Same 60 seeds at each depth; 12 and deeper read alike on them. The 300-seed survey was at depth 6 only.)
   COST, and a correction to my own doc: a part that reaches the axis is NOT restricted 127 times at depth 6. Only the halves that reach or touch the axis halve again, so it is linear in the depth: a segment through the axis asked whole costs 23 restrictions at 6, 47 at 12, 79 at 20, 119 at 30, 159 at 40 (0.31, 0.43, 0.48, 0.60, 0.75 ms), then refuses as now. An ask clear of the axis costs the same at every depth (7 restrictions). The "127" is corrected at the site in the pushed head.

5. MY RECOMMENDATION: `HALVING_DEPTH` 6 → 20. One constant. At 20 a part is down to 1e-6 of its knot span, past where an arc that close to a pole is refused by the chord budget anyway (its true speed is 1/d); the worst through-axis ask costs 79 restrictions, half a millisecond. Then: arc 58 written out as a static row (its spread over the turns the hosted run drew, with the two turns that read 827.7 and 1422.1); the fuzz row's allowance restated on what it rests on, which is the choice 2 (a part not at the cap has its lever within twice its true distance) with the measured worst beside it, and re-surveyed over 300 seeds at depth 20 on all three surfaces before the push; the depth-2 static witness and mutant move to a shallower-than-shipped cap that the witness reds.
   What I would not claim even then: a spread bound as a theorem. Between the hull lever's direction and the knot span's whole speed charged to a short part, the ratio to the true speed moves with the cuts; the survey is the evidence.
   If you would rather not deepen: the row's family is cut to arcs at least 0.03 of a radius from the axis for the spread assertion (soundness asserted on all), 1.5 stands on 1.381 over 300 seeds, and the near-pole dependence is filed with the table above.

STILL OWED AFTER THIS RULING, in order: this fix; the cone's tilted sections probe (item 14.5; drafted, not run); item 10's second arm (the control-certify arm: no admitted net reaches it; the sentence is at the arm, the mutant will be listed as surviving) and item 11 (the next-stretch's-levers spelling: caught by the search only, pre-checked); items 12, 13, 15, 16; the teapot row; the 1e-12 times, peaks and splits; all mutants on the final tree (the 14, plus the two tube ones, the two arms, item 11's: pre-checked on a tree three edits back, both tube mutants red the static quarter row and the family row); the pre-push list; the seven reds on the new origin/main alone; the report with the PR body.
