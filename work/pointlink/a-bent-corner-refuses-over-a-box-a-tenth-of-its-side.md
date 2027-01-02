---
id: a-bent-corner-refuses-over-a-box-a-tenth-of-its-side
kind: issue
title: Over a box a tenth as wide as its side is long, a corner with a bent rail refuses in some shapes that every member answers
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`curve_pair::meet`, for a bent quadratic rail and a straight side that ends at its start, the side's length the
variable: `answered_rows::corner`, over 60 shapes (three slants of the side, four ways for the rail, five bends)
with the side `0.5` m long, at `Sym<Interval>`.

**Measured** 2026-12-25 on `05e24de4d8`: all 60 answer over `± 0.01`, and 47 over `± 0.05`. At nine members of
each box all 60 answer the one corner. Of the 13, eight spend the walk's budget and five are open at
`CarrierRead::PieceClear`, before the walk: those five are the side at a slant of `-2` against the rail
that leaves along `(0.5, 0, 1)`, at every bend.

At bare `Interval`, which no drive runs at, a corner over `± 1e-6` refuses: the corner's gap reads as wide as the
box there, so it is not proved to be at one place and answers for nothing.

No document is known to meet this. **Done** when the thirteen answer, or the row says why they should not.
