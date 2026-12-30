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

The time grows with the number of lines and not faster. Two ways to less of it,
neither tried:

- a move keeps the sections it marched for the next time round. A section is of
  two moved surfaces and the ball it is read over, and taking a cut off changes
  the surfaces in no way, though it can widen the ball;
- one refusal names every cut that it can see is in the way, and not the first.

What must stay: a body whose cuts need not come off is moved with all of them
on, and a line comes off only where a move refused on it.
