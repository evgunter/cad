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
and a good rod tilted 30° with its origin 10 km up its axis was refused
in band at ε 1e-12. A coaxial pair whose two records state their origins
far apart along such an axis would read its offset with the same noise,
and could escalate where the two records are one carrier.

## Cure

`Real::axis_foot` reads a point's foot on a stored axis with error-free
products, so an offset between two axes near the extent need not name a
rounded point. Measure a pair first: two rods on a 30° axis and along
(1, 2, 3), origins 0 and 10 km up, at ε 1e-12.
