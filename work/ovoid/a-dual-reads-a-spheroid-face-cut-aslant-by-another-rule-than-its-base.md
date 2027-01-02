---
id: a-dual-reads-a-spheroid-face-cut-aslant-by-another-rule-than-its-base
kind: issue
title: A dual reads the area of a spheroid face cut aslant by another rule than its base
status: open
opened: 2027-01-02
priority: P3
cost: M
---

DUAL-DESIGN opens with a dual's value being its base's run, bit for bit. The
area of a spheroid's face with an edge aslant is the certified quadrature's at
`f64` and `Interval`, and at a dual the rule's over the edges
(`rule::face`, `crates/geom-brep/src/props/curved/spheroid/rule.rs`), since a
dual has no quadrature lane. The two agree to 1e-13 and are two numbers.

A sensitivity refuses as `MeasuredValueDrift` where its pass's value differs
from the base's in a bit (`crates/editor-core/src/stackup.rs`). No document
measures a volume or an area today, so nothing meets it. One that did would
refuse such a body. That is why this is P3 though a design page discloses it:
nobody is known to need it yet.

**Why not the quadrature's value at the dual.** The certified quadrature costs
140 to 330 µs a panel, for each round of its refinement. And its value turns
on the rounds that the walk in `topo` asks of it for the body's target, which
a face alone does not know. So the dual's walk would have to run its base's
lane and carry the rule's tangent beside it.

**True when done.** Both read one number, and a sensitivity of a cut
spheroid's volume or area is had.
