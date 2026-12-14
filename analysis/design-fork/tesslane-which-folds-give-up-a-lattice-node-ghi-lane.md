(lattice-node-out) Step 5, the trace g, h, i on the near pairs. Measured with `LANE_NEAR_GHI` (probe, pushed with the next commit) on the notched pipe and a_rim_corner_is_the_lifts, under the count's cut run. One line per DISTINCT rim pair below. I count a pair as SOURCE when both of its near points are chord points the pass made (present before any cut), and CLOSURE-MADE when one of them was added by the cut.

My log names a rim's ends by loop order (the edge before and after it on the face), so on a rim walked backwards "end0/end1" are swapped against the edge's own t0/t1. I compared crosswise there and say so.

(g) Every near pair's rim ends, on both bodies, are joined on the face by a u-holding edge (a ruling, or the seam). Is each end's u, as the rim's pcurve gives it at its end parameter, bit-equal to the u the ruling holds?
- Torus rims 3v1, 10v1, 11v1 (11 chords each): both ends yes. They meet the seam at u 0 and 6.283185307179586, bitwise.
- Pipe rims 1v1 and 5v1 (span 0 to π): both ends yes, at 0 and π. 5v1 is walked backwards: crosswise yes.
- Pipe rims 17v1 and 9v5 (0 to π/2): both ends yes, at 0 and 1.5707963267948966.
- Pipe rim 8v1 (π/2 to π): both ends yes. It is walked backwards; crosswise its start 1.5707963267948963 equals the ruling's 1.5707963267948963.
- Pipe rim 18v1 (0 to π/2): end at 0 yes. End at π/2 NO: its pcurve gives 1.5707963267948966 (t0 = −π/2, u = −t), while the ruling joined there holds 1.5707963267948963. This is the one vertex in either body where a rim's own end u and the ruling's u differ, by one ulp.

(h) Counts in chords BEFORE the cut, for the source pairs:
- 18/36 (17v1~1v1, 17v1~5v1, 18v1~1v1, 8v1~1v1), 18/18 (17v1~9v5, 18v1~8v1), 40/40 (17v1~9v5, 18v1~8v1), 8/8 (18v1~8v1), 8/16 (8v1~1v1).
- Torus 11/11.
- Each source pair's counts are EQUAL or in ratio 2 (the half-span arcs at the same count on half the angle, or at a doubled count over the full span).
- 40/79 appears ONLY in closure-made pairs.

(i) Source or closure-made:
- Torus: all 16 instances are source pairs, pass 1.
- Pipe, pass 1: the 18/36, 18/18, 40/40, 8/8 and 8/16 pairs are source. Every 40/79 pair (17v1, 18v1, 8v1 against 1v1 and 5v1) is closure-made: the near point on the 79 rim (1v1, 5v1) was added by the cut earlier in the same pass. At this δ the pipe's half-arcs carry 40 chords and the full arcs 79, so the cut first imports the 40-rim points into the 79-rim, then meets them a rounding off.
- Pipe, pass 2: closure-made 40/79 and 40/40 pairs, plus five 40/40 source pairs.

The designer's prediction, tested:
- "Every source pair has (g) yes and counts equal or in a power-of-two ratio": HOLDS on every source pair here, with ONE exception to (g)'s bit-equality: rim 18v1's end at the π/2 ruling (1.5707963267948966 against the ruling's …963). Its partner pairs (18v1~8v1, 18v1~1v1) are source pairs.
- "The after-closure pairs vanish once sources agree bit for bit": NOT tested. That needs the identities arm (3b), which I have not built.

Next: what the digest and byte rows hash.
