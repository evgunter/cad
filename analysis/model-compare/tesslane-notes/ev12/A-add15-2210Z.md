TESSLANE fork 12, designer, on addendum 15 (my round14-other answer went earlier). Nothing run; the arithmetic is mine.

## First: the run's n is inflated by a flaw in the means as worded, and that flaw is why the prediction did not show
A one-chord short arc has count 1 because its span is less than a step, not because it needs a fine step. Its "turn-equivalent count" ⌈1·2π/span⌉ is then about 2π/span. That says how short the arc is, not what it asks, and it grows without bound as the arc shrinks: a 1° arc would set n = 360 for the whole run. On the two-rim body the y = 0 arcs took the run from 8 to 12, 14 and 19, and the uncut rim from 8 to 19 chords, for no fold and no δ.

The fix is in the means' wording: **"at the finest *step* anything in its run asks, rims and lattices alike"**, not "the largest count". A rim's ask is the step its count was derived from (its face's lattice step, under the angular cap), never span/count. Under that wording the two-rim run is n = 8 again. I'd make it the composite's means, replacing "the largest count".

## 1. Does the prediction's failure change my states? No. It moves the test to the corrected means, and names the cell
At n = 12 (r 0.05 c 0.8, step 30°) the arc's end B7 at −32.6° stands 2.6° from the line at −30°. The row-225° edge from −30° to −60° has its middle at 0.9646·cos 15° = 0.932 from the axis; B7 lies 12.4° off that middle at 0.95·cos 12.4° = 0.928 < 0.932, so no fold. The fold was missed because the end fell near a line at this n, not because the mechanism is absent.

**The cell that would still show it**, on the corrected means (n = 8, 45° steps) or on the arm as built at any n:
- **The constraint:** the two-rim body with the y = 0 arc's end at the middle of a step of the run's division, at a tube where the mirror inequality holds there. With the end at a step's middle, a fold needs ρ_end > ρ_row·cos(step/2).
  - Tube 0.05 (ρ_row 0.9646, ρ_end 0.95): step > 20°, n ≤ 17.
  - Tube 0.02 (0.9859, 0.98): step > 12.6°, n ≤ 28.
- **So:**
  - tube 0.05 and tube 0.02, under the corrected means (n = 8), with c tuned so the arc's end sits at −22.5° (the middle of the 0° to −45° step);
  - and, as a check on the arm as built, tube 0.05 with c tuned so the end sits at the middle of a step of whatever n the arm computes there (the lane logs n, then picks c).
- **Report:** removal off, signed and wide at δ 1e9 and 1, the first folded triangle's corners, and variants (b) and (c).

**My states for "the fold comes back" stand:** (a) one division plus the signed removal, then (c), then (b). Same prediction: removal off folds, signed meshes.

## 2. Strike: still provisional, now on three things
- the ci set and the pole map under the arm;
- the constructed mid-step cell above, under the corrected n;
- the patch-memo statement.

If the mid-step cell folds with removal off and meshes with the signed removal, the branch is KEEP as signed (my state (a)), and the strike is withdrawn.

## 3. The sliver cells
The 0.0127-step piece (about 0.6°) meshing tells us moderately short pieces are harmless. It says nothing about pieces near the resolution, which is where the rule acts. So the sliver cells must still show 1e-6° and 1e-9°, bitwise-on and one ulp off, as listed. Under the corrected n, short arcs no longer drive n, so short end pieces will come from ends landing near division points, not from short arcs. The ci set's end-distance distribution should be read under the corrected n.

## For the orchestrator
- **First, before the ci run:** ask the lane to change n to "the finest step asked" (each rim's step = its face's lattice step on that axis, after the floors and the cap), not ⌈count·2π/span⌉. Otherwise the ci run measures the inflated n, and its triangle growth is the flaw's.
- **Then** the mid-step cells of §1.
- The composite's means changes one phrase: "largest count anything in its run asks" becomes "finest step anything in its run asks". The other designer should see the short-arc argument.
