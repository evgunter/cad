---
id: a-heading-at-interval-widens-at-every-turn
kind: issue
title: At Interval a heading's box is multiplied at every turn, and a sum of the angles would hold it where the corners are real
status: open
opened: 2027-01-02
priority: P2
cost: M
---

`UnitVec2::turned_by` (`crates/geom-core`) multiplies a heading's box by the
turn's own sine and cosine box, so the box grows at every `.turn` and every
swept arc. Read off one sum of the angles it stays as wide as the sum's. The
widths are in
[the survey of drawn corners](a-shallow-drawn-legs-end-is-fixed-only-as-well-as-its-pen.md)
("What the sum buys at `Interval`"): 80 corners of 0.4 to 1.2 rad give a last
corner a box of 2e7ε turned step by step, and 0.018ε off the sum, at ε = 1e-9.

On a nearly level outline it is the other way round, by up to 13 times: there
the sum is rounded at π's size, which the fall divides by. At `f64` the sum is
wrong there, so an `f64` heading stays turned step by step.

**What closes it**, as proposed and not built: one direction held as two
readings, the ray turned and the ray read off the sum, with their boxes met.
Open: whether a scalar door exists for two readings of one number, and what
`Sym` and `Dual` read of such a pair.
