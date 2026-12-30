---
id: a-shell-that-lays-cuts-again-marches-every-section-once-for-each
kind: issue
title: A shell that lays a wall's cuts again takes a whole move more for each of them
status: open
priority: P2
cost: M
opened: 2026-12-29
---

Where an inset slides a round wall's seam past what it met, the offset door
moves the body with that line of cuts off and lays it again. It finds the lines
one at a time: it moves the body as it stands, reads which cut the refusal
names, and starts over with that line off too
(`replace_face::offset_charts_staged`). Each time round marches every moved
section of the body again, those of walls that no cut is on included. A body
whose cuts all stay is moved once and pays nothing.

| Body | its seams in the way | clear |
|---|---|---|
| a rod with one hole | 5.3 to 6.2 s | 2.2 s |
| a pipe tee | 1.9 s | 1.1 s |
| a rod with two holes | 11.7 s | 4.2 s |
| the same rod, united from two lengths | 23 to 37 s | not taken |

Over 99 bodies that a review drew, whose cells the move changed, the median was
10 s and the worst 40 s. All at opt level 1; the last two rows and the 99 on a
loaded machine, so only the ratios say much.

The time grows faster than the number of arcs, since more arcs are both more
lines to take off and more sections to march each time. A rod of 10 mm in equal
arcs with one through hole of 6 mm, by a wall of 1 mm, on a quiet box, one run
each:

| Arcs | shell | with the cavity gate |
|---|---|---|
| 8 | 7 s | 18 s |
| 16 | 11 s | 30 s |
| 32 | 33 s | 98 s |
| 64 | 91 s | 261 s, refuses |
| 96 | 195 s | 502 s, refuses |

The gate asks whether such a cavity crosses itself, and at 64 and 96 arcs it
spends its budget of cell pairs without an answer
(`the-f64-cavity-gate-refuses-thirty-two-valid-shells`).

Two ways to less of the first column, neither tried:

- a move keeps the sections it marched for the next time round. A section is of
  two moved surfaces and the ball it is read over, and taking a cut off changes
  the surfaces in no way, though it can widen the ball;
- one refusal names every cut that it can see is in the way, and not the first.

What must stay: a body whose cuts need not come off is moved with all of them
on, and a line comes off only where a move refused on it.
