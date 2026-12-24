---
id: a-curve-sides-end-is-run-on-to-its-edges-by-a-count-of-ulps
kind: issue
title: a graph's side is run on to its edge's end where the gap is within few_ulps, a count of roundings the corner rule holds nowhere
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## Finding

Found by ONEROUND's corner-readings unit, merging main into the reading
PR 9588 states: an enclosure is met with an exact side as it is, and no
site holds a count of roundings standing for a computation's error.

`crates/topo/src/injective.rs:11900`: `Curved::misses_by_a_rounding`
(called at `:27129`, where the graph piece takes its span) runs a curve
side on to its edge's own end where the curve's move over the gap, its
certified rate times the gap, is within `chart_slack`, which is
`few_ulps` of the side's extent. The points it admits are the edge's
own, so no face point is dropped and no line is widened by it. What the
count decides is whether the piece is read at all: a gap one ulp past
it is refused, and nothing in the curve says why there.

## Not yet

The rule's reading: the parameter the piece stops at is an enclosure of
the edge's end, and the piece runs to the end where that enclosure holds
it. That needs the gap's two parameters kept as enclosures from where
they are read (`Along::ending`, the piece's `reached`), which are `f64`
pairs today. Not traced: which bodies need the slack, and by how much.

**P2 and not P1**: the points it admits are the edge's own, so no false claim
is known to follow, and no body is known to refuse for it.
