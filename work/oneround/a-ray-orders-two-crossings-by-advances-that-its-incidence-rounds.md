---
id: a-ray-orders-two-crossings-by-advances-that-its-incidence-rounds
kind: issue
title: A ray orders two faces' crossings by advances that a small incidence rounds, so a point metres outside a thin wedge reads inside
status: closed
opened: 2026-12-27
priority: P0
cost: H
branch: oneround/solid-contain-quotients
closed: 2026-12-27
pr: 11880
---


`ray_walk.rs`, `first_count_as`, orders two crossings of a ray by their
advances against the band. A planar face's advance is a quotient by the ray's
cosine to it (`solid_contain.rs`, `PlaneCross::t`), good to `u·D/cos`, and it
carries no slack. A ray that runs nearly along a thin wedge's sharp edge meets
the wedge's two faces closer together than that, so the exit can be counted
before the entry, and the point reads `In`.

**Main answers wrongly**, by the review of PR 11767 (MAJOR 1,
`review/crossing-lines-gap/report.md` on
`oneround/review-crossing-lines-gap-d5cea8c4` @ `3071446fbe`). The body is a
triangle (0,0) (1,-w) (1,w), extruded and turned, `w` log-uniform up to 0.1.
Points stand metres outside, and all sixteen rays may be used:

| ε | vertices out to | main wrong of 20,000 | PR 11767 wrong of 20,000 |
|---|---|---|---|
| least | the origin | 4 | 564 |
| least | 1 m | 9 | 638 |
| least | 300 m | 404 | 1,957 |
| 1e-9 | the origin, 1 m | 0 | 0 |
| 1e-9 | 300 m | 14 | 26 |
| 1e-6 | the origin, 300 m | 0 | 0 |

In 7 of 300 unions of such a wedge with a 0.1 m block, at the least ε and out
to 300 m, main loses the block, with no refusal. PR 11767 loses it in 20 more.

**The cure** is the order that `oneround/solid-contain-quotients` builds: which
of two crossings comes first is one crossing's elevation off the other's
carrier, with nothing divided by the incidence, and a pair in band sets the ray
aside. PR 11767's half of the ray waits for it: main's charge on an edge's gap
hides most of these, and that PR takes the charge away.
