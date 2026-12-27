---
id: a-turn-about-an-axis-encloses-what-it-keeps-as-wide-as-the-turn
kind: issue
title: Parts that turn on one another over a wide range are left open though every member is alike: a level arc, a gap and a meeting
status: open
opened: 2026-12-27
priority: P1
cost: M
---

Until 2026-12-27 `Mat3::rodrigues_by` (`crates/geom-core/src/linalg/mat.rs`) spelt a rotation's diagonal entry `t·nᵢ² + c`, with
`t = 1 − c`. For the axis itself that was `(1 − cos θ) + cos θ`: 1 at every angle, and over a box of angles as wide as twice the
cosine's range. So a point turned about z over θ in 0.01 to 0.02 had a height that moved by the thickness times θ²/2.

Seen in the tour's one-link chain, its assembly finished at its own node (the sweep-leaf switch deleted): over 0.01 to 0.02 rad
its members are built alike, and 51 readings stayed open, the first a `SeparatingRead::Apart` on ± 4e-7 for parts 2 mm thick
at one height. Over 3e-5 rad two are open, both `MeetRead::Meets` on `[0, 1.06e-8]`, which may be another cause. (Run at ε 1e-9 at
`Sym<Interval>`. The entry was the cause: 2e-3 · 0.02²/2 is 4e-7, and it goes with the cure below.)

**That is cured**: the entry is `1 − (1 − cos θ)·(nⱼ² + nₖ²)`, which names the cosine once and is 1 for the axis itself. The row is
`a_turn_over_a_box_keeps_its_axis_whole` in `mat.rs`.

**What is left**, the same chain with the cure in: over 0.01 to 0.02 rad 22 are open of 51, and none is a plane's height. Twelve are
`EdgePairPose::LevelArc`, the first on `[-3.14257, 3.14252]`, an angle that nothing narrows; eight `SeparatingRead::Apart`; two
`MeetRead::Meets`. PR 11896's folds of the arcsine move none of the 51 (run).

Done when the chain's assembly leaves nothing open over 0.01 to 0.02 rad, or each of the three has a row of its own.
