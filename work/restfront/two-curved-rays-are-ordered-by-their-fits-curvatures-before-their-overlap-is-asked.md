---
id: two-curved-rays-are-ordered-by-their-fits-curvatures-before-their-overlap-is-asked
kind: issue
title: Two curved rays are ordered by their fits' curvatures before their overlap is asked, so a loop that only touches along two fits is refused as crossing itself
status: open
opened: 2026-12-30
priority: P1
cost: M
---

## Finding

Found by the fourth review of PR 11603, at `9c9b93fba8c`.

`TieReads::ray_pair` (`crates/topo/src/validate.rs`) reads how two sides that
leave a vertex along one ray stand to each other. For two straight edges it asks
first whether they overlap (`census::line_overlap`), and says `Along`. For two
curved ones it asks `tied_vertex::read_tie` first, and `census::curved_overlap`
only where that says `CurveAlike`. `read_tie` levers the difference of the two
curvatures at the edges' own length, `½·Δκ·arm²`. A fit's certificate bounds
where it runs and not its curvature, so for two fits of one curve that is far
more than the gap between them: the tie is `Ordered`, one way or the other, and
on one of the two ways a touch is a decided `LoopCrossesItself`.

**What it does.** A loop of no width whose two passes are different fits of one
arc, each a cubic interpolated through its own points, on six walls (the bore
and outside of a tube, a rod, a cone, a ball, a torus):

| points on the two passes | ε | crossing (false) | undecided | passes |
|---|---|---|---|---|
| 64 and 71, 71 and 64, 40 and 64, 64 and 40 | 1e-9 | 5 of 24 | 5 | 14 |
| the same | 1e-6 | 0 | 24 of 24 | 0 |
| 64 and 64, one point beside each end moved 0.02 ε along the wall | 1e-9 | 6 of 12 | 0 | 6 |
| 768 and 768, the same points from the other end, on a rod | 1.37e-12 | refused in 1.3 s | | |

On the cone and the ball 64 against 71 passes and 71 against 64 is refused. The
last line is rounding: a fit's second derivative is off by about `u·n²`.

**It only refuses.** A figure of eight on the same splines passed nowhere. No
body is known that finishes on main and meets it: such a loop has to touch
itself along the run, and `finish` wants a record of that. The function is
main's, and a plane's loop reads it too; on a curved face tier 3 asks it since
PR 11603.

## The trial fix

The review asked `curved_overlap` before `read_tie`, as the straight arm does.
At 1e-6 all 24 pass. At 1e-9 the six moved ones pass, and three of the five
false crossings. The figure of eight is still refused everywhere, the
`loop_crossing` and corner rows stay green, and 1,800 random loops do not
change. What it leaves:

- 40 points against 64, whose gap is near the band.
- **An overlap that is not decided falls through to the tie**, which decides
  again (768 points at the least ε, `Exhausted`). It has to leave the pair
  undecided.
- Two edges within 0.3 ε of each other whose end tangents differ by that over
  one knot span are two rays at first order (`tied_vertex::tied`), before any
  of this. That is the slope's half of the same fault:
  [the tie check's trust in a fitted slope](the-tie-check-calls-two-edges-apart-on-a-splines-fitted-slope.md).
- The walk is asked again for each tie, 54 s to 315 s in the slow case
  ([its cost](../sectarms/the-pair-walk-of-two-fits-of-512-points-takes-seconds-and-is-walked-again-by-each-reader.md)).

## Rows owed

71 against 64 points on a cone, both ways round, at the default ε and at 1e-6,
and the figure of eight on the same fits.
