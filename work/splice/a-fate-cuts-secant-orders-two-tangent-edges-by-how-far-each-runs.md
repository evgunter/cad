---
id: a-fate-cuts-secant-orders-two-tangent-edges-by-how-far-each-runs
kind: issue
title: A fate cut orders a spline edge against the edge it leaves along by their chords to midpoint
status: open
opened: 2026-12-23
---


Found while reading `crates/topo/src/boolean/fate.rs` for any other
reading of a side from corners or samples, after
`splice/a-fate-cuts-ring-winds-by-its-corners-and-skips-its-arcs`.

`fate::place` finds the corner of the dropped face that a kept edge
leaves into by the edge's tangent, and one order down by its bend where
it leaves along a bound. A spline or spiric edge has no bend to read
(`star::Departure::bend`), so there `place` reads again with
`fate::leaving`'s secant: the unit chord from the vertex to the edge's
midpoint, against each bound's own chord to its own midpoint.

**By reading, not run.** That chord turns off the tangent by about
`κ·l/4`, `l` the edge's length. Of two edges that leave one vertex along
one ray and bend the same way, the longer one can turn further by its
chord while it bends less. The two then order by how far each runs, and
not by which side of the other it lies on. `place`'s docs already say so
of a tie, where the secant is not read.

What follows was not driven. A wrong answer that leaves no corner is
`Limit::NoCorner` or `SeveralCorners`, a refusal of a valid boolean. Where
the face has two corners at the vertex the cut could start in the wrong
one.

**What is owed:** a body that reaches it, or the reason none can; then a
reading of the two edges over a stretch both run, or a refusal.
