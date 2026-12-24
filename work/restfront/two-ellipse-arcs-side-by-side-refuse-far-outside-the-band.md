---
id: two-ellipse-arcs-side-by-side-refuse-far-outside-the-band
kind: issue
title: two ellipse arcs that run side by side refuse as undecided or unread at gaps tens to thousands of times the band, so an honest thin wall between two ellipses does not finish
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3]
---

Found by PR 10188's reviewer. `geom_brep::curve_pair::meet` cannot tell
two ellipse arcs apart where they run close beside each other, though the
gap is far outside the band, and check 9 (`validate::spans_meet`) then
refuses the face. The refusal is typed and nothing wrong ships, but the
body is honest: two circles pass from about 20ε, the reviewer found.

The bodies are laminas on `z = 0`. The outer loop is the arc from 20° to
160° of the ellipse of semi-axes 4 and 2 about the origin, closed by lines
through (−5, −3) and (5, −3). The ring's top side is the arc from 60° to
120° of a second ellipse, a gap `g` inside the first, closed by two
corners below. Check 9's words, by `g` over ε, at each of g = 3, 10, 11,
20, 30, 45, 100, 300, 1000, 3000 and 10⁴ times ε:

| the second ellipse | ε | `RingContactEscalated` | `RingContactUnread` | finishes |
|---|---|---|---|---|
| the first moved down by `g` | 1e-6 | 3 to 100 | none | from 300 |
| | 1e-9 | 3 to 300 | none | from 1000 |
| | 1e-12 | 3, 10, 30 to 3000 | 11, 20 | from 10⁴ |
| concentric, semi-axes 4 − g and 2 − g | 1e-6 | 3, 10 | 11 to 30 | from 45 |
| | 1e-9 | 3, 10 | 11 to 30 | from 45 |
| | 1e-12 | 3, 10 | 11 to 45 | from 100 |

So the moved one is refused at gaps up to 1e-4 at ε 1e-6, 3e-7 at 1e-9
and 3e-9 at 1e-12. P2: the refusal is safe, and a wall that thin is rare.

**What would close it:** a pair clear of the band by its own distance
reads apart. A lower bound on the two arcs' distance, asked before the
search for their meetings, would do it, as for the splines of
`a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3`.

`validate::tests::an_edge_pair_the_reader_gives_out_on_refuses_by_name`
uses the concentric pair at 20ε as its unread pair, so it goes red when
this closes and needs another.

## What is left (2026-12-24)

Check 9 asks first whether two edges are apart
(`geom_brep::curve_pair::apart`). At ε 1e-6 both pairs of the table finish
from 11ε, and at 1e-9 the moved one from 300ε. The number of pieces it takes
goes as the gap's square root, so closer than about 3e-7 on arcs this long
its readings run out (`apart::PAIR_VISITS`) and `meet` answers as before:
the table's 1e-12 lines stand.
