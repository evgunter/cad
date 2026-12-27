---
id: a-turn-about-an-axis-encloses-what-it-keeps-as-wide-as-the-turn
kind: issue
title: A turn about z encloses the height it keeps by the turn's whole width, so parts that turn on one another over a box leave their faces' gap open
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
---

`Mat3::rodrigues_by` (`crates/geom-core/src/linalg/mat.rs`) spells a rotation's diagonal entry `t·nᵢ² + c`, with `t = 1 − c`. For
the axis itself that is `(1 − cos θ) + cos θ`: 1 at every angle, and over a box of angles as wide as twice the cosine's range.
So a point turned about z over θ in 0.01 to 0.02 has a height that moves by the thickness times θ²/2.

Seen in the tour's one-link chain, its assembly finished at its own node (the sweep-leaf switch deleted): over 0.01 to 0.02 rad
its members are built alike, and 51 readings stay open, the first a `SeparatingRead::Apart` on ± 4e-7 for parts 2 mm thick
at one height. Over 3e-5 rad two are open, both `MeetRead::Meets` on `[0, 1.06e-8]`, which may be another cause. (Run at ε 1e-9 at
`Sym<Interval>`. That the entry is the cause is by arithmetic: 2e-3 · 0.02²/2 is 4e-7.)

**Cured**: the entry is `nᵢ² + c·(nⱼ² + nₖ²)`, which names the cosine once. It is 1 for the axis's own entry and the cosine
for one across it, so a turn about x, y or z keeps its bits at `f64` but where `(1 − c) + c` had rounded off 1. For any axis it
is the narrower by `2·nᵢ²` of the cosine's width. The row is `a_turn_over_a_box_keeps_its_axis_whole` in `mat.rs`.

**The figures again**, the same tree with an entry of 1 for the axis itself (the spelling `1 − t·(nⱼ² + nₖ²)`, alike there):
over 0.01 to 0.02 rad 22 are left open of 51, and none is a plane's height. Those 22 are not this row's: twelve
`EdgePairPose::LevelArc`, eight `SeparatingRead::Apart` and two `MeetRead::Meets`. So that chain is still not certified over
such a box, and PR 11896's folds of the arcsine move none of it (run).
