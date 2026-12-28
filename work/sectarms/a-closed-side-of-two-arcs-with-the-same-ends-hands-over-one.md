---
id: a-closed-side-of-two-arcs-with-the-same-ends-hands-over-one
kind: issue
title: A side that two arcs close hands over one of them where the partner's edge is the other
status: open
opened: 2026-12-24
priority: P3
---

`one_run` (`crates/topo/src/boolean/spline_known.rs`) takes two edges along
one side of a chart as one run where their ends meet, either way round. On a
side that closes on itself and is held as two arcs, both arcs have the same
two end points. Where the first face's edge is one arc and the second face's
is the other, the second is dropped as already handed over.

The pair then refuses `PairTangency::Boundary`, since that half of the side is
known to nobody. It is a refusal and never a wrong body: a row not handed in is
read by the boundary pass. No pose that reaches it has been seen; it is read
off the code.

## Fix

Compare a point inside each run as well, their middles on the carrier, or
compare the two images' spans along the side in the chart.
