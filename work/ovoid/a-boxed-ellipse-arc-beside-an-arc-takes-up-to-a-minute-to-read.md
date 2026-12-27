---
id: a-boxed-ellipse-arc-beside-an-arc-takes-up-to-a-minute-to-read
kind: issue
title: An ellipse arc beside another arc, over a narrow box, takes up to a minute to read
status: open
opened: 2026-12-27
priority: P2
cost: M
---

One read of a pair (`crates/profile/src/meeting.rs`, `read`) at `Sym<Interval>`, of an
ellipse arc and another arc that share a vertex, takes up to two minutes in a test build. A line
beside either takes a tenth of a second on average.

- **Where**: boxes of a few ε, and arcs whose size is some tens to thousands of ε with a
  box a quarter as wide. Of 356 such joints drawn, seven took more than 10 s. At boxes of
  a millimetre and more on arcs of a metre they take some 3 ms.
- **It is not a corner's cost**: the slow reads end in a refusal or in an answer alike, and they take
  as long before the reader was told of a segment's own ends (58 s and 52 s on one draw).
- **Two half ellipses that make a loop**, one of them with a semi-axis known to a millimetre,
  take 10 s a validation. An outline of that kind is a sketch.

`a_joint_of_an_ellipse_arc_and_an_arc_cleared_over_a_box_crosses_nowhere_else`
(`crates/profile/src/boxed_joint_fuzz.rs`) draws them.

**Where the time goes.** Of 14 stacks sampled over 40 s of those draws, 10 were in the
subdivision that offers two conics' roots (`half_angle.rs`, `certified_subdivision_touching`)
and 3 in a foot's search. So it is mostly not the cause of
`a-moving-foots-bracket-is-found-by-trying-every-width-from-one-unit-up`, and curing
that one leaves most of this. Over a box, nearly every step of the subdivision near the
vertex is undecided, which is a guess and not measured.

- 2026-12-27 — **It takes memory too.** One pass over the pairs of a slot whose ends
  are half ellipses, 1.4 m by 0.6 m, each size known to a millimetre and the whole
  turned by 0.4 rad, takes 6.7 s and 1 GB in a release build, held until the symbolic session
  ends. Three passes in one session hold 3 GB. Along the axes a pass takes 1.6 s
  and 0.16 GB.
