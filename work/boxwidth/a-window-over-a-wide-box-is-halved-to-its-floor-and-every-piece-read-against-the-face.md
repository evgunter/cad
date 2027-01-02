---
id: a-window-over-a-wide-box-is-halved-to-its-floor-and-every-piece-read-against-the-face
kind: issue
title: A window of an edge over a wide box is halved to its floor, and every piece is read against the face
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`boolean::carrier_touch::off_face` shows a window of an edge off a curved face by halving it: a piece not shown clear of
the carrier is halved again, down to the tangency floor, and each one's ball is read against the face on the way. Over a
box wider than the pieces, none can be shown clear, so every piece of the window goes to the floor. A piece finer than
the box says no more than the one it came from.

**Counted** (a unit wall, one window 0.5 long of a line that touches its cylinder, ε 1e-6, one box):

| half-width of the box | pieces, each read against the face | time | answer |
|---|---|---|---|
| 0.1 | 1,537 to 2,047 | 6 to 25 s | refused in band |
| 1e-3 and narrower | not counted | about 1 ms, its members included | off the face |

Of 600 drawn windows the 53 boxes of 0.1 took 89 s, and all the others under 1 s. The floor is an eighth of the square
root of ten tolerances, so at 1e-9, by reading, the walk stops at the piece budget (4,096, `geom_core::bisect`) and not at the floor.

**What a document needs to reach it, by reading and not run:** a parameter that moves a curved face or an edge beside it
by about a tenth of its radius, with the edge near a touch of the face's carrier off the face. The drive asks its whole
box first, so it pays this once a window before it splits.

**What would answer it:** stop halving where the piece is no longer than the box makes its middle wide, since no half of
it can be shown clear either. That leaves the window where it is left now, refused in band.

PR 11933 ends the walk where the piece's middle may be a meeting inside the face, which these windows' middles are not. The
other windows that it leaves are in `a-window-is-halved-to-its-floor-where-the-faces-boundary-reaches-its-middles-ball`.

**Closes when** a window over such a box costs what one over a narrow box does, with a row that counts pieces.
