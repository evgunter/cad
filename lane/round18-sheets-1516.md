corner-readings, round 18, step 1: the sheets fix and the row-3 gate. Your four messages from 13:35–13:48 reached me only at 15:05, after the r16 runs had finished; treat my 15:00 r16 report as provisional. Runs P and Q are going now.

THIRD PRINT: where lune 1v3's s = e = [0, π] comes from
- Both ends come from the POLE vertices 1v1 and 2v1. Their image ends on u are [0, π], a hull of the half turn. The lines (seam 2v3 at π, the meridian 1v1 at 0) are exact.
- The `encl` fold drops an end only when `b.facts` names its vertex singular. In the engine walk, `Windows::reading` attaches tier-3 facts {1v1, 2v1}, so there the poles are filtered. Wherever a Boundary carries no facts (facts = None), the pole end is folded in, and every cell in the half reads Missed.
- CORRECTION to my 13:33 report: row 3 is red under encl ALONE (CORNER_MODE=encl, with or without SLACK2 or INNER). CR_INNER is not the cause. My earlier gate check cut its output off before the row-3 lines. My row-3 probe builds its boundary via `boundary_of`, which has no facts, which is how the red showed.
- In the r13 walk the lune pair certifies at the root, so no lune cell ever reached `sheets` there. Whether a walk boundary without facts reaches `sheets` in other bodies I have not checked (posed boundaries are one candidate).

THE FIX (switch CR_SHEETFIX), the stand-in, not the real form:
- In the `encl` closure, an image end whose vertex lies on the chart's singular set is never folded, whether or not facts are attached. "On the singular set" is read by `singular_ends(surface, b, vertex point, band)` returning a pole or an apex at the question's band.
- I did not build the real form (each end's type taken from where extent_of found it); that needs typing through extent_of's rows.
- A posed line's hull is NOT covered by this stand-in.

ROW 3 GATE: cells near own, other, own ± a turn, the north and south pole latitudes in the own half, and straddling the own half's meridian.
- Run on the two lunes (f64 only: two_lunes is an f64 door), and on a half-disc lune revolved a half turn at f64 and at Interval.
- main: GREEN everywhere.
- r13 gates: RED everywhere (every own cell reads Missed).
- r13 gates + fix: GREEN everywhere, at f64 and at Interval.
- Row 2 (verdict + extent clause, no splits clause): GREEN on main and on fixed r13.

MUTANTS (verdict | row-2 extent clause | row 3), on main and on fixed r13:
- (a) half-turn shift: main Holds | RED | RED; fixed Holds | RED | RED (on the lune pair; the half-turn-lune row reads its own mid off the mutated extent, so it stays green there).
- (b) empty extent: main Holds | RED | RED; fixed Holds | RED | RED, at f64 and at Interval.
- (c) no turn-copy search: main Holds | green | RED (±turn clauses); fixed Holds | green | RED.
- (d) the pole's end let in (CR_MUT18D): fixed Holds | green | RED, every clause Missed, at f64 and at Interval. On main it cannot fire: main's mode never runs the `encl` fold.
- The verdict holds under every mutant, on both states.
- The ball guards under (a) and (b) are running now.

BUILD for P and Q: r13 gates + CR_SEAM3 + CR_SHEETFIX. No WINLINE, no singular snapping, no cut.
- Q adds CR_NEAR in the equality form: on_side iff p.min(q) == 0, past iff p.min(q) >= 0, posed lines plain. The diff print is on in Q.
- Legs: the r16 union, plus rows 2 and 3.
