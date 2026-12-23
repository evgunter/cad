---
id: a-foot-inside-a-boxed-spline-is-proved-no-nearer-than-the-boxs-width
kind: issue
title: A foot inside a spline that moves with the box is bracketed no narrower than the box's width and never admitted
status: open
opened: 2026-12-22
priority: P2
cost: H
design: true
refs: [a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory]
---

`geom::one_foot::search` reads the carrier at `f64` places, and
`geom::places::at_place` enters each as an unknown of its own
(`Real::from_computed`). At `Sym<Interval>` over a box the read door
declines on an unknown, so a residual at a place is read on its interval
value alone, as wide as the box. The foot's search therefore proves no
bracket narrower than the box's width, and `solved::decide_admit`, which
enters the candidate the same way, leaves its residual undecided.

Measured (2026-12-22): the rail from `(p, 0, 0)` to `(1, 0, 1)`,
`p = 0.5 ± 0.01` m, and its own point at `t = 0.5`. The search lands on
`0.5` exactly; its bracket is `(0.4921875, 0.5078125)`, 1.75 cm along the
rail; `curve_foot_on` refuses on `± 4.6` mm. Each such search tries up to
48 brackets, twice, and takes 70 to 170 ms, its forms kept for the
session. At the held interval's own end the foot is proved, since the end
is read as the caller holds it (`Reads::end`).

So over a box a point-on-span reading answers at a boxed spline's ends and
where its value clears, and escalates at a point inside it that lies on it
at every member. A meeting of a boxed spline's interior with anything that
has no closed form escalates.

**The question.** A bracket's end is a number the search chose, and its
claim, that the residual changes sign between two numbers at every member,
is about those numbers: `Real::from_place` states exactly that, and the
read door reads it. `at_place`'s docs decline it because some callers hand
it a found iterate. Whether the bracket's ends may enter as places, and
what the admission then checks at a candidate, is DL5.2's
(`crates/geom-core/README.md`).

**Who reads it.** Every caller of `Curve3::settle_foot`: the curve-pair
walk and `Span::contact`, the pair section's re-anchored ends and window
(`pair_section.rs`), and the certificate's spline end (`certify.rs`).
