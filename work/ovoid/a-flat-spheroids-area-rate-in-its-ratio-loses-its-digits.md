---
id: a-flat-spheroids-area-rate-in-its-ratio-loses-its-digits
kind: issue
title: A flat spheroid's area rate in its ratio loses its digits past 1000 to one
status: open
opened: 2027-01-02
priority: P3
cost: M
---

At a dual, the rate of a spheroid face's area in the ratio loses digits as the
spheroid flattens, about as `u/κ²`: off by up to 3e-10 of its size at 1e-3 to
one, 3e-8 at 1e-4, and by more than itself at 1e-6, where a cap above
`s = 0.3` of a unit spheroid reads `−7.6e-5` for `+4.7e-6`. The value keeps its
digits. Where a `DualInterval` reads the face it holds the truth, widely.

The closed form had it before PR 12425 and has it still. Found by that PR's
review, against an oracle of 40 digits. To 100 to one, where the rows stop,
it is under the rounding of the face. Which term cancels was not traced.

**True when done.** The rate keeps its digits to 1e4 to one, with a row.
