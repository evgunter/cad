---
id: a-boolean-on-a-degree-29-wall-takes-thirty-seconds
kind: issue
title: A Boolean on a solid with one rational wall takes 5 s of CPU at degree 11 and 30 s or more at degree 29
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by the review of PR 10431 (LATHE), and measured again at its end:
release, CPU seconds, the solid 2 m tall with one elliptic wall `(p, 1)`, less
a brick over `[0.5, 2] × [0.4, 2] × [0.7, 3]`.

| degree | 2 | 11 | 16 | 19 | 23 | 29 |
|---|---|---|---|---|---|---|
| subtract | 0.6 | 5.0 | 9.6 | 13 | 19 | 35 |
| its volume | 0.08 | 1.2 | 2.6 | 2.7 | 3.9 | 7.8 |

Main takes 4.8 s at degree 11 and refuses the solid itself past it. The
review's own cuts, before the last fixes of that PR, took 37 to 55 s at 21 and
86 to 121 s at 29. At its end they take 22 to 39 s at 21 and
43 to 68 s at 29. The time was not profiled.

Every volume in the table is ±2.2e-6. The review's cuts come out far wider:
`a-solid-cut-from-a-high-degree-wall-keeps-a-wide-volume`.

Degrees 3, 4, 5, 7, 8, 12, 15, 20 to 22 and 24 to 26 refuse at once, "a crossing
it located cannot be placed on the face", those to 8 on main too: the net's
rounding decides which. That is the Boolean's, and not this row's.
