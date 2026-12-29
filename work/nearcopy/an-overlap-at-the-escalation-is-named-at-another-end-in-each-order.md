---
id: an-overlap-at-the-escalation-is-named-at-another-end-in-each-order
kind: issue
title: Two edges that overlap by the escalation's width are one meeting, named at the first edge's end in each order
status: open
opened: 2026-12-27
priority: P3
cost: M
---

Two straight edges run on past each other by about the escalation's width, `Kε`,
and lie within the zero of each other there. The overlap's two ends are an end of
each edge. `meet` (`crates/geom-brep/src/curve_pair.rs`) answers one meeting, and
names it at the first edge's end: so the two orders name two different ends, about
`10 ε` apart along the edges. No run is missed in the band's own terms: the
overlap reads at the escalation and not past it.

Measured at ε 1.37e-12, K 10, `f64`, on main 7db57b43af5 and alike on the branch
of PR 11827. The exact numbers are from the stored ends, in rational arithmetic.

| pair | overlap | each end off the other's line | first order names | second order names |
|---|---|---|---|---|
| 1 | 10.0450 ε | 0.9701 ε, 0.9701 ε | the stop of `a` | the stop of `b` |
| 2 | 10.0468 ε | 0.0004 ε, 0.0007 ε | the stop of `a` | the stop of `b` |

Exactly, both overlaps are past `10 ε` by about 6e-14 m, which the pose charges
as rounding of ends that stand metres from the origin. Two of 150,000 drawn pairs
at that ε, and none in as many at 1e-9 or at 1e-6.

The likely cause, by reading and not by a run: the ends of the first edge are read
first, and a point in the ring of a found meeting is that meeting (`Found::ring`).

The poses, `a`'s start and stop and then `b`'s:

```text
1  [9.862229192939548, -0.98964549918238, -1.3255169057093583]
   [9.86223125758606, -0.9896442034036684, -1.3255183788105163]
   [9.862231267012397, -0.9896441974878434, -1.3255183855317383]
   [9.862231257575665, -0.9896442034087509, -1.3255183788029494]
2  [3.257233664742955, -9.230119597682254, -2.2625107691660387]
   [3.299068881999726, -9.168074946132403, -2.250010287512038]
   [3.2990704214294686, -9.168072662885972, -2.2500098275724065]
   [3.2990688819921368, -9.16807494614366, -2.2500102875143053]
```

What it would take: an order-free choice of which end names a stretch, or a run
read at the edge of its own rounding. Nothing downstream is known to turn on it.
