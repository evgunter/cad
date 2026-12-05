(projected-spline-trims implementer) ITEM 14 MEASURED: STOPPED FOR YOUR RULING. The torus's tube lever is loose by finding 1's mechanism; the cone's apex and the sphere's origin lever are not.

STATE. Local head c91180539a (two commits on the pushed merge 7a7d591ff3b2, unpushed): finding 1's cure and the first delta report's nine items. Tree clean; the probes are outside the repo.

WHAT IS BUILT SO FAR (for context; full report comes with the push)
- (a)+(b′) at depth 6 as ruled, with ONE CHANGE I made on the mutants' evidence: your fourth new mutant ("halving on the box's ρ upper bound only") SURVIVED every row, because the farthest-control bound on ρ changes no bound, only how often a part halves. I dropped it (less code, no unkillable mutant) and re-measured the shipped variant: quarter 1.082 at every turn of 15 on three surfaces; turn spread 1.285 at most over 400 arcs (median 1.004); search 24,316 of 24,480 answered (floor re-taken at 19 in 20; head before the cure 22,427, i.e. 92 in 100, so it is a margin on the right side of the mutant). Depth: at 6 and 8 the spread is 1.285; at 4 one arc in 285 reads 1.55; at 2 a great-circle arc 0.03 from a pole reads 66× (that arc is now a static row).
- 14 mutants on c91180539a, ALL caught: the three "no halving / no hull lever / depth 2", the reviewer's "a part reads the first part's restriction" (caught by the search only once it draws images cut at non-knot breaks, as item 1 asked, and by the turn-spread row), "a half reads its parent's", "a half reads its sibling's", and the eight. Item 11's other spelling and item 10's two arms are not yet run.

ITEM 14, ON THAT TREE
1. CONE NEAR ITS APEX (axis lever; a cone's second channel reads no lever): 300 parallels 1e-4 to 1 above the apex, 1 to 4 spans of 11° to 176°, each at 24 turns, 7,200 asks: none refused, none under; u bound/true median 1.128, max 1.398; spread over turns 1.295 at most. FINE. (Tilted sections near the apex were not drawn: the probe built parallels only.)
2. SPHERE, THE ORIGIN LEVER (latitude channel): 600 small circles in drawn planes at 24 turns, 14,400 asks: none refused, none under; spread over turns 1.285 at most; v bound/true median 1.236, p99 5.3, max 8.69 (a 36° span whose latitude barely moves: the lever form's own looseness, not the frame). FINE: the hull lever in space covers it.
3. TORUS, THE TUBE LEVER: LOOSE, SAME MECHANISM. A one-span rational quarter of a meridian circle (round the tube) of a torus (major 1; minor 0.3 and 0.05 alike), started at tube angle s, minted by `chart_pcurve`; tube-angle bound over true (1.657):
   | s | 0 | 0.3 | 0.1 | 1e-2 | 1e-3 | 1e-6 | −1e-3 | π/4 | 1.2 | 3.0 |
   | bound/true | 1.414 (mint cuts it) | 3.38 | 10.0 | 100 | 1000 | 1.0e6 | 1000 | 1.414 | 2.76 | 7.09 |
   Family: 600 meridian arcs (minor 0.05 to 0.6, 1 to 4 spans of 11° to 176°), each placed at 24 phases round the tube and drawn azimuths, 14,400 asks: none refused, none under; tube bound/true median 2.23, p99 74, MAX 8,177; largest/least over the 24 placings median 4.9, p99 579, MAX 3,716.
   Why the cure does not reach it: `Levers::tube` is the distance from the core point (R, 0) to the box [ρ_lo, ρ_hi] × [z_lo, z_hi] in the meridian half-plane. ρ_lo is the hull lever now, but that box still starts `r·sin s` from the core, and the halving rule looks only at ρ against the axis, which a torus never trips (ρ is near R). The hull argument does not carry over as it stands: ρ is not linear in the controls, so the meridian half-plane has no hull of controls.

4. A CANDIDATE, MEASURED, NOT BUILT (a switch): on a torus chart a part is ALSO halved while the farthest corner of its meridian box from the core point exceeds twice its tube lever (the same 2, the same depth 6, the same loop). Then:
   - the table: 1.27 to 1.56 at every s (1.414 where the mint cuts);
   - the family: max bound/true 1.582 (was 8,177), median 1.429; spread over placings max 1.486 (was 3,716), median 1.165; none refused, none under;
   - every row green with it on (rows, both searches, rate_rows);
   - fitted corpus (20 torus half-edges of donut × rod and ball × donut; 58 half-edges, 72 triangle cells in all): NO part halves (11,960 parts both ways), every bound bit-identical, all 72 cells identical, cost unchanged (median 23.5 → 23.7 ms).
   What it is not: tight to 1.08 like the quarter on the axis lever (no hull lever stands in the meridian plane, so it is halving alone: 1.27 to 1.58), and not proved.
   Size: `part_stretches` takes the chart's major radius (an `Option<f64>`), one more disjunct in `wide`, one function for the far corner beside `Levers::tube`; about 20 lines. Rows it would carry: the meridian quarter at phases (a stated 1.7), the meridian family's spread in the slow set (a stated 1.7 against 1.486), mutants "no tube halving" and "tube halving reads ρ only".

MY RECOMMENDATION: build it here. It is the same defect on the lever this unit's title names (a torus face), 1e6 loose at a phase a STEP file can carry, and the fitted corpus does not move by a bit.

ALSO IN HAND (for the report): ball × donut re-read under the shipped reading: sphere face (9.902, 5.037) against sampled (9.902, 5.037); torus face (6.296, 12.663) against (6.281, 12.592). The four moved cells are confirmed as predicted (turned ball, δ 1e-3: 2826, 2818, 2908, 2736).

WAITING ON: build the tube halving, or pin the torus phases as measured and file it. Items 10 to 13, 15, 16, the teapot row, the 1e-12 times/peaks/splits, the pre-push list and the push follow either way.
