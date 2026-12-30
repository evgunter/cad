---
id: two-ellipse-arcs-side-by-side-refuse-far-outside-the-band
kind: issue
title: two ellipse arcs that run side by side refuse as undecided or unread at gaps tens to thousands of times the band, so an honest thin wall between two ellipses does not finish
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3, long-splines-side-by-side-a-few-bands-apart-refuse-at-check-9]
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

**Since the apart proof (2026-12-26, the review of PR 11567).** The table is from
before check 9 asked `geom_brep::curve_pair::apart_past_ends`. With it, on two
poses of the same kind, 11 ε at 1e-6 is shown apart, which the reader of
meetings alone refuses. At 1e-9, 11 ε and 20 ε still refuse and 30 ε answers.
At 1.37e-12 the concentric pair answers from 100 ε and the moved one from 300 ε.

**Since the apart proof's larger budget (PR 11603, `nets::PAIR_VISITS` 2^16).** The
concentric pair of the table, at 1e-9, answers at 20 ε and still refuses at 12 and
15 ε. What decides is the arcs' length against ε: with semi-axes 4 s and 2 s, 20 ε
answers up to s = 1e9 ε and refuses from 1e10 ε, at 1e-9 and at the least ε alike.

**What would close it:** a pair clear of the band by its own distance
reads apart. A lower bound on the two arcs' distance, asked before the
search for their meetings, would do it, as for the splines of
`a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3`.

`validate::tests::an_edge_pair_the_reader_gives_out_on_refuses_by_name`
uses the concentric pair at 20ε as its unread pair, so it goes red when
this closes and needs another.
