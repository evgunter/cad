---
id: a-turn-about-an-axis-encloses-what-it-keeps-as-wide-as-the-turn
kind: issue
title: A turn about z encloses the height it keeps by the turn's whole width, so parts that turn on one another over a box leave their faces' gap open
status: open
opened: 2026-12-27
priority: P1
cost: M
---

`Mat3::rodrigues_by` (`crates/geom-core/src/linalg/mat.rs`) spells a rotation's diagonal entry `t·nᵢ² + c`, with `t = 1 − c`. For
the axis itself that is `(1 − cos θ) + cos θ`: 1 at every angle, and over a box of angles as wide as twice the cosine's range.
So a point turned about z over θ in 0.01 to 0.02 has a height that moves by the thickness times θ²/2.

Seen in the tour's one-link chain, its assembly finished at its own node (the sweep-leaf switch deleted): over 0.01 to 0.02 rad
its members are built alike, and 51 readings stay open, the first a `SeparatingRead::Apart` on ± 4e-7 for parts 2 mm thick
at one height. Over 3e-5 rad two are open, both `MeetRead::Meets` on `[0, 1.06e-8]`, which may be another cause. (Run at ε 1e-9 at
`Sym<Interval>`. That the entry is the cause is by arithmetic: 2e-3 · 0.02²/2 is 4e-7.)

**The spelling that would do**, over a unit axis: `1 − t·(nⱼ² + nₖ²)`. It is 1 exactly for the axis's own entry, and for any
axis its width is `(1 − nᵢ²)` of `t`'s, where the present one's is `nᵢ²` of `t`'s and the whole of `c`'s beside it. It
moves the last bits of every turned body at `f64`, so its goldens have to be read. The `Sym` form is a
constant already; why the read door does not take these gaps from it was not looked into.

Done when a turned cap's height is one number over a box of angles, with a row, and the figures above are taken again.
