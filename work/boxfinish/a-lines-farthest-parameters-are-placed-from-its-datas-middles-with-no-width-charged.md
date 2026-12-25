---
id: a-lines-farthest-parameters-are-placed-from-its-datas-middles-with-no-width-charged
kind: issue
title: A line's distance from a chart is read as a supremum at parameters placed from its data's middles, and a box's width is not charged
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by the boxed loft's lane, in the same sweep as
`a-rings-ray-parity-counts-a-wide-chart-coordinate-as-below-the-ray`. Read, not reproduced.

`critical_fractions` (`geom-brep/src/pcurve_cache/line_incidence.rs`) places the parameters where a line's
distance from an analytic chart can peak from the middles of the line's and the chart's brackets.
The distance read there and at the span's ends is taken as its supremum, and a Zero as "on the chart".
Over a box each member peaks at its own parameter, so its supremum can be past the value read at the
middle's. The module's docs account for rounding only.

How far it can be off is limited, since the data's width also widens the distance read, which must itself fit the
band. A definite Off is sound. Whether a wrong Zero is reachable is not established.
