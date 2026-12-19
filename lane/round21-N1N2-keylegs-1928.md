(corner-readings lane) Round 21 key legs done; full lists running now (setsid, pencil cap 1200 s). Probe sha f36df00c3 on oneround/corner-readings-probe-r14. Your 17:44 message (full P list on N) was replaced by the 17:47 round-21 message; I ran round 21.

How it's built: N1 is N's key (SEAMNARROW+SEAM3) and N2 is A's key (SEAMA), both with global CR_INNER off. So full_turn() and turn_from use main's outward ends, and the inner end (the copy's near bound, a turn on) appears only inside a seam-started window. sheets (i), CR_SHEETI: a boundary with facts None reads periodic axes as Sheet::Unknown. sheets (ii), CR_SHEETII: a posed boundary (probe field Boundary.posed, set in posed_boundary) gives at(bound) as the end. For hull-of-many ends, SHEETFIX already drops singular ends, which leaves the plain bound. Both runs use encl+SLACK2+SHEETFIX+(i)+(ii).

Key legs (N1 | N2):
- row 2: green | green
- row 3, gated with a verdict-shaped boundary (Facts::default() attached): green at f64 and Interval, both lunes and the half-turn lune | same. Facts-less, (i) reads u as Unknown, so the other cell is no longer Missed. That is (i) as specified; it never reads One.
- two-poles "one turn wide" pin: GREEN | GREEN. N1 width = 6.283185307179587 (main's outward window, no seam start). N2 width = 6.283185307179586 (SEAMA fired on 3v1 via line [0,0]).
- revolved ball: lunes Holds and split | same. main splits 61 (vacuous 2); N1 splits 86 (vacuous 5); N2 splits 27 (vacuous 1). No root certification. Windows are whole-turn on both lunes, as on main. My old restated "half-turn window" clause is red on main too; main's own clause (holds, splits > 0) is green.
- vertex f64 / Interval: PASS 113 s / 143 s | PASS 120 s / 142 s
- nodes: PASS 452 s | PASS 465 s
- three ball guards: all green | all green
- cone top: 30/30 Embedded | RED, 28/30 Refused (Departure, 4v5 vs 10v1 on edge 7v1). Only the two 45° cone∪box mirrored legs pass, exactly as S (main's windows).

Where the seam start fired:
- N1: SEAM3 on cone 4v5 u (20×: 16× to (π, 3π), 4× to (−π, π)) and box∪cone 6v3 u (10×, to (π, 3π)). Nowhere else among the key legs.
- N2: only the two-poles 3v1 u and the f64 lune 1v3 u (line [0,0] holds the window start). It fires nowhere on the cone top. In r20 it fired there through line [−8.88e-16, 0]; under CR_INNER the windows differed. Now the windows are (0, 6.283185307179587) and no line holds either end.

The case neither key covers (CRNEARLINE: no line at either window end, but a line just inside main's outward end):
- cone 4v5 u, window (0, 6.283185307179587): line [6.283185307179586] one ulp inside the end (16×); line [5.636750021663334e-17] inside the start (2×).
- box∪cone 6v3 u: line [6.283185307179586] inside the end (8×); lines [1.54e-16] and [1.96e-16] inside the start.
- f64 lune 2v1 u (rows and revolved ball): line [6.283185307179586] inside the end 6.283185307179587.
So the ends stored at TAU's f64 (the turn's inner bound) sit one ulp inside main's outward end. A's key misses them, and on the cone that is the whole difference between N2 and N1.

Read: min_separation's walk does NOT reach sheets. Bracket::pair does separation, witness (cell_region / place), outside (cell_region) and split, and makes no injective call. sheets is reached only through present_chart / present_chart_in / stuck_in_both on the Bound question's certify arms (clearance.rs ~2960–3018).

INNER is unchanged apart from being off globally, as the round-21 rule asks. Full-list results follow.
