---
id: segment-curves-line-net-reads-the-strides-far-end-a-box-at-interval
kind: issue
title: segment_curve lays a line's net on the stride's far end, a box at Interval on the quotient arm, while a profile's walls lay theirs on the side's vertices
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by BOXFINISH's line-edge lane (PR 9641), from a measured red on
its first head.

## Finding

`sweep::skin::segment_curve` (public through `sweep` and `pncad`) lays
a line's degree-1 net on the start and the stride's far end
(`SketchLine::eval` at 1). The stride's far end is a box at `Interval`
wherever its director is a chord's quotient, so a hand-built line's net
there holds a control point that is no point. A loft's chord-length
knots then refuse it (`CarrierKnotNotAPoint`). PR 9641's first head
laid every wall this way, which turned
`loft_profiles_door::at_interval_a_point_polygon_lofts_on_its_value_channel`
and `bool6r1_probes_interval::a_forward_stack_builds_at_interval_at_every_station_count`
red (gate run 50604358441). A profile's own walls now take the side's
two vertices instead (`skin::side_curve`), so two spellings of a line's
wall net remain: the vertices for a profile's walls, the stride's end
for the public door.

## What would close it

A net whose far control point is a point wherever the line's vertex is
one. That means either the description carries the vertex as a point
the stride is held against, or the public door takes the far vertex
from its caller and states how it is held against the stride. A row at
`Interval` on a hand-built quotient line through `segment_curve` would
pin it.
