# PR 12527 at 92f5ae666a5: a vertex on two passes of its spline

Base: main at 90cf92455ef, which has the code of 3aebeb8233d. u is the file's
stated uncertainty.

**Verdict: REQUEST-CHANGES**, for finding 1. None of my files is lost, and the
idea is right.

## The sets, main against head

| set | files | main reads | head reads | lost | same bytes |
|---|---|---|---|---|---|
| 62 drilled bodies, 1e-9 | 62 | 62 | 62 | 0 | 62 |
| the same cut to 7, 8 and 9 digits, 1e-9 | 186 | 119 | 119 | 0 | 119 |
| variants, 1e-9 | 248 | 215 | 215 | 0 | 215 |
| the three kinds at 1e-6 | 264 | 260 | 260 | 0 | 260 |
| at 1.37e-12 | 48 | 40 | 40 | 0 | 40 |
| cones, 1e-9 | 312 | 232 | 232 | 0 | counts the same, bytes not compared |

Every file of the 808 that refuses gives the same words as on main.
`VertexToOtherPass` appears in none. So these sets say that the change is safe for
such files, and nothing about the new rule itself. That is what follows.

## What the rule does with two passes

`probe_trim` hands `spline_trim` curves of my own, in both versions
(`tp.py`, `tp2.py`; results in `curves.txt`, `short-edges.txt`). The true passes
are found apart, by dense samples of the curve, each refined. u = 1e-6.

| curve | answer |
|---|---|
| hairpin, sides 0.5 to 9 u apart, over a long edge | handed on as the whole curve, as on main |
| the same, 11 and 30 u apart | the right stretch |
| hairpin 0.5 or 0.9 u apart, edge of 1 to 25 u, or round the turn | refused; ambiguous in truth |
| self-crossing, one vertex at it or within 0.9 u | refused; 1.5 u or more away the right stretch |
| the loop between two vertices at the crossing | the loop, right; main reads no length |
| **edge of 2 to 9 u from beside the crossing, on the second pass** | **the whole loop, silently**: finding 1 |
| cusp, vertex at it | one pass |
| closed spline, vertex at its start, 0.3 to 1000 u beside it, across it | as on main |
| closed figure of eight, from or to its crossing | refused, or finding 4 |
| curl that reaches 16 to 600 u | refused to or from its crossing; read round it or past it |
| **a curve that leaves by half a metre and comes back between samples** | **one pass, silently**: finding 3 |

**Proved or sampled?** The finding of stretches is proved: a piece is dropped only
where its control points' box holds it off the vertex. Whether the curve *left*
between two stretches is sampled, at three points of each dropped piece.

**Cost.** Level over all the curves (568 ms against 566). Faster on a spline of
many spans (coil of 1000 points: 14 ms against 20). A curve that passes its vertex
2000 times takes 214 ms against 64.

## Findings

1. **MAJOR. A short edge that starts at a crossing is silently read as the whole
   loop.** `one_run` counts a run only where `a.over.1 < b.at`. An end inside the
   10 u stretch about its own start is then no run, the true edge drops out of the
   count, and the long run from the other pass is "the one run left".
   - Curve: start 0.3 u past the crossing on its second pass, end 2 to 9 u further.
     Main reads 0.933013..0.933013, right. Head reads 0.066987..0.933013. At 12 u
     it refuses, as meant.
   - File: `prism.py` writes sound prisms of plane sides with that short side. Main
     reads them with the right volume. Head refuses, and blames the file for a miss
     of 0.85 m "EdgeOnDescription" that is the loop the reader added.
   - It takes an edge under about 10 u at a self-crossing, so it is rare. I saw no
     wrong body ship. But it is the silent wrong choice that the PR is there to end,
     and main is right in these cases.
   - A pair so near is still a run: count it, and the vertex refuses.
   Confidence: high, in `prisms.txt` and `short-edges.txt`.
2. **For judgement: some sound files with edges of ordinary size are lost.** In the
   same prism with a side of 15 or 1000 u, one end 0.3 u from the crossing, head
   refuses and main reads it right. The edge alone is ambiguous. The file is not:
   the other run lies 0.85 m off the edge's own wall. `spline_trim` does not see the
   walls. With both findings, 28 of the 112 prisms are lost. None of the 808 files
   is of this kind. Say so in the row at least; the cure would be to ask the walls
   when two runs are left. Confidence: high.
3. **MINOR. "No stretch is stepped over" is true, but two can be made one.** Where
   a dropped piece is within 10 u at its two ends and its middle, the curve is taken
   not to have left, however far it goes between. `hidden3` leaves by half a metre
   between: its passes at 0.234 and 0.516 come out as one, and the nearer is taken
   with no word, as on main. It takes a spline of many spans that returns on a
   regular step. The box of the piece's control points would prove it: split until
   they all lie within 10 u, or a point of the curve is past it. Confidence: high.
4. **MINOR. A vertex at its own end of the domain hides a second pass.** A closed
   figure of eight that starts at its crossing, edge from 0.25 to the crossing:
   read as 0.25..1.0 in silence, though 0.25..0.5 fits as well. The PR states this
   rule, but the row's "where more are left the vertex refuses" does not hold for
   it. Confidence: high.
5. **MINOR. The refusal's advice does not serve.**
   - It offers an ε_in ten times finer than is needed. For a second pass at
     2.97e-7 m it says "below 2.97e-8". At 2.5e-7 the prism reads, with its right
     volume; at 2.9e-8 it refuses for another reason.
   - At an exact crossing it asks for ε_in, and the run's tolerance too, below
     1.7e-16 m, which no one can give. The distance there is rounding.
   - It says "the two must stand apart" and names the vertex, not the edge nor its
     curve. What a reader can do is state the edge on a curve cut to its own
     stretch, and it does not say that.
   Confidence: high.
6. **MINOR, tests. Four arms the PR states are held by no unit row**: the seam
   counted once, a vertex's own end kept, every pair a run on a closed curve, and a
   stretch in the band dropped. See below.
7. **NOTE.** A loop that stays within 10 u of the vertex is taken or left in silence,
   and a second pass between 1 and 10 u away is not refused. Both are stated.

## Mutants

`mutants.py`, one debug build with a switch, against the 9 unit rows of
`geometry.rs`. The integration runs were too slow to finish, so "survives" means
those rows only.

| arm | result |
|---|---|
| 2, 3. stretches always, or never, run together | red |
| 7. the start's own stretch not asked of a run | red |
| 9. every pair a run | red |
| 12. the vertex named, start for end | red |
| 13. more than one run not refused | red |
| 14. the distance told | red |
| 15. the one run not taken | red |
| 16. the box's distance not floored | red |
| 1. stretches told at u, not at 10 u | **survives** |
| 5. a closed curve's start counted twice | **survives** |
| 6. a vertex at its own end of the domain not kept there | **survives** |
| 8. a run through the start of a closed curve not counted | **survives** |
| 10. a stretch in the band, past u, counted as a pass | **survives** |
| 4, 11. a coarser stop; the foot not held in its stretch | survive; each moves a parameter slightly at most |

5 and 6 cover for each other at a closed curve's start, which is where the unit row
looks.

## Style

- `passes` is a good use of the control hull, and its doc says why it ends.
- `choices` does two things, the seam and the domain's end, and answers a made-up
  `Pass` with `off: 0.0` and no stretch. An enum would say "settled" or "open".
- `loops ||` in `one_run` counts every pair of a closed curve, and the reason is in
  the doc of `one_run` alone.

## Run, and not run

Run: release builds on every set above; the curves and prisms; the mutants in a
debug build. Not run: the whole suites, clippy. The two rows on rods were read, and
their tests were not run here.

## The prisms

`files/` has six of them, and `python3 prism.py` writes all 112 (numpy).
`exact_in1` and `exact_out2` have a vertex exactly at the crossing, at the end and
at the start of a side of 1000 u. Main reads the first and refuses the second, head
refuses both, and both are sound.
