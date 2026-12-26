---
id: long-splines-side-by-side-a-few-bands-apart-refuse-at-check-9
kind: issue
title: Two long splines side by side a few bands apart refuse at check 9, so an honest thin wall between them does not finish
status: open
opened: 2026-12-26
priority: P2
---

Found by the review of PR 11567, which made check 9 read splines. Before it
these bodies finished, and so did the ones whose loops cross. The refusal is
typed (`RingContactUnread`) and nothing wrong ships.

**The bodies.** A plate with a hole whose spline side runs along the outline's
spline side for 60% of its 2 m, the side drawn as five curves. How many of
the five finish, by gap:

| gap | ε 1e-9 | ε 1e-6 | ε 1.37e-12 |
|---|---|---|---|
| 10.5 ε | 0 | 0 | 0 |
| 20 ε | 1 | 5 | 0 |
| 100 ε | 4 | 5 | 0 |
| 1e4 ε | 5 | 5 | 1 |
| 1 cm and 10 cm | all | all | all |

So what refuses stands 1e-7 m apart or closer at ε 1e-9, 1.05e-5 m at 1e-6 and
1.4e-8 m at 1.37e-12. Two waves 3 m long, of 16 or 64 spans, finish 1e-6 m
apart at ε 1e-9 and refuse 1e-7 m apart. Where edges meet at a point and do not
run along each other, 90 of 90 honest bodies finish at each ε, down to 10.5 ε.

**Why.** The strip that parts two pieces needs them flat to within their gap,
so the pieces grow as the gap's square root shrinks, and the search
(`geom_brep::curve_pair::apart::nets::search`) stops on its budget. The reader
of meetings gives out on such a pair too.

The same on two ellipses: `two-ellipse-arcs-side-by-side-refuse-far-outside-the-band`.

**What would close it:** a bound that follows the two pieces' shared bend, so
that the count does not grow as the gap shrinks. To try first: the *difference*
of the two edges' second derivatives in place of their sum, which SECTARMS's
near-lofts lane is about to read for two edges that bend together.
