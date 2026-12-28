---
id: a-ball-cull-stays-open-where-a-walk-finds-the-touch-it-could-not-clear
kind: issue
title: The ball cull stays open beside a walk that refuses a window about a touch, so a rod with a bell certifies over no box
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-25
pr: 11083
---

**The document.** A rod of radius 1 and length `L = 2 ± h`, unioned with a 60° flare of tube radius
0.5 on its rim, at `Sym<Interval>`, ε 1e-9. With the walk's own cuts off the record
(`a-tangent-pairs-walk-leaves-every-cut-it-tried-open-on-the-record`), what the union leaves open at
`f64` and over the box alike, at `h` = 1e-10 and 1e-6, is `EdgeFacePose::Clearance`, 3 times. At 1e-3
`topo::SeparatingRead::Gap` is open twice beside it. A drive certifies no leaf at any of the three: it
refuses 8 of 8 on budget, `Undecided`, after 7 splits.

**Who asks.** The three are the ball cull (`curve_face::pose::culled`) ahead of the three walks of the
flare's arc against the rod's wall: one on the span past the rim's window, two for the departure from
the rim. The arc's circle touches the wall, so its margin is `−Kε`, the edge of the band's gap, and it
reads −9.99999989e-9. Rounding decides which side: the same pair built by hand reads it `Negative`, and
with the wall moved by 4e-16 leaves it open.

**Why it stays.** `Cull::settle` drops the reading where the answer has a point of the conic on the
surface, since then no member was culled. Here the walk refuses a window about the touch. Off the span
that leaves an answer with no meeting; at the span's end, a refusal that `departure` reads past. Neither
hands the cull a point.

**What closed it.** The walk says whether it read a cut at zero (`half_angle::ReadPast::touched`), a
reading decided over the box. Such a cut puts a point of the conic within twice the band's zero of the
surface, short of the `Kε` that a cull shows, so no member was culled and `Cull::settle` leaves nothing.
It says that a point of the whole conic is on the surface, not that the pair meets on the span.

The document leaves no `Clearance` open at any of the three `h`, nor at 1e-8. It still certifies over no
box: the signs of `HarmonicCrest` part between the lanes
(`which-conic-is-read-across-the-other-parts-a-box-from-its-members`), and at 1e-3
`topo::SeparatingRead::Gap` stays open twice.
