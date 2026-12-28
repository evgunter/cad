---
id: a-coaxial-cylinder-pair-is-read-at-a-foot-rounded-at-its-stored-origins-distance
kind: issue
title: A coaxial cylinder pair reads its axis offset at a foot rounded at the stored origin's distance, so tilted rods stored far off may escalate at 1e-12
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by `nearpoint/cylinder-axis` (2026-12-24), looking for siblings of
the slide it took out of a cylinder face's reading. Read from the code,
not measured on a pair.

## What

`geom_brep::carrier_eq::at_consumed_extent` re-anchors a cylinder pair's
second description at the foot of the extent's centre on its axis
(`crate::anchored_at`), and the axis offset is then read at that foot.
The foot is a rounded point: on an axis off the coordinate axes it
stands off the line by about an ulp of the stored origin's distance.
`cylinder_data`'s offset rejects from the first axis's own stored
origin, and rounds again at that one's distance.

A cylinder face read its stored rims against a foot slid the same way,
and a good rod tilted 30° with its origin 1 km up its axis was refused
in band at ε 1e-12. A coaxial pair whose two records state their origins
far apart along such an axis would read its offset with the same noise,
and could escalate where the two records are one carrier.

## Cure

`Real::axis_foot` reads a point's foot on a stored axis with error-free
products, so an offset between two axes near the extent need not name a
rounded point. Measure a pair first: two rods on a 30° axis and along
(1, 2, 3), origins 0 and 10 km up, at ε 1e-12.

## Read 2026-12-26 (nothing run)

- Still so: `at_consumed_extent` calls `anchored_at`, whose axis arm is `geom::Line::foot` (`origin + dir·t`, plain arithmetic), and `cylinder_offset` then takes `perpendicular(p2 − p1, a1)`, also plain. `Real::axis_foot` is not used on this path.
- Who reads it: the coincidence ladder (`ladder_reading`) and `cylinder_data_at`, which `topo::boolean::carrier_pair::cylinder_pair_data` hands on. A cure in `cylinder_offset` alone would not reach the foot, which is rounded before it.
- About the pair to measure: at 10 km a coordinate's last place is 1.8e-12, so a tilted axis's stored origin can itself stand about 1e-12 off the line. At ε 1e-12 that is the input's own offset, which an error-free foot keeps. A pair at 1 km (last place 1.1e-13) tells the reading's noise from the record's.
