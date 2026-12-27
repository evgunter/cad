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
(`crates/profile/src/boxed_joint_fuzz.rs`) draws them. Which search spends the time has not
been looked at.
