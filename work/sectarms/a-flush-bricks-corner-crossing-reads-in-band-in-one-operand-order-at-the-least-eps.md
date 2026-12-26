---
id: a-flush-bricks-corner-crossing-reads-in-band-in-one-operand-order-at-the-least-eps
kind: issue
title: At the least ε a brick flush in a beam refuses with the beam first and builds with the brick first
status: open
opened: 2026-12-25
priority: P2
cost: E
refs: [10478]
---


A brick `[0, 1.5] × [0, 1.1] × [0, 1]` set with its corner on an edge of the
beam `[-2, 2] × [-0.5, 0.5] × [-0.5, 0.5]`, flush with its bottom, and turned
180° and 11 to 80 ε about that edge. At ε 1.37e-12 `brick ∪ beam` and
`brick ∩ beam` build at every one of those 70 turns; with the beam first both
refuse at every one, as `Escalated { Coincidence(CornerCrossing) }`. At 1e-6
and 1e-9 both orders build.

Turned 0° it is the same for 68 unions and 34 intersections, and main builds
all but 14 of those in one order as well. Turned 180° main refused both
orders at a cut of the star's own, which PR 10478 moved.

A union should not hang on which solid comes first: the two orders pose one
crossing. Which margin the two read apart is not traced; that this pose shows
it at the least ε alone points at rounding. A brick at a reflex corner refuses
in one order at every ε, for a reason of its own
(`work/sectarms/a-dropped-pieces-middle-is-placed-clear-of-nothing.md`).

What would close it: the corner's crossing read one way in both orders, with
these turns as its row. The refusals of one order only in PR 10478's sweep at
that ε: 301 poses of 2,520 here, 151 on main.
