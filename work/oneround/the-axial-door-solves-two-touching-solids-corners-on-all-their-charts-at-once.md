---
id: the-axial-door-solves-two-touching-solids-corners-on-all-their-charts-at-once
kind: issue
title: The axial offset door solves two touching solids' corners on all their charts at once
status: open
opened: 2027-01-02
priority: P3
cost: E
---

Where two solids touch at a corner, their vertices share one point. The planar
and the general offset doors solve each solid's corner on its own surfaces first,
and keep one point only where those agree to ε (`replace_face::touching`).
`offset_charts_together` (`crates/topo/src/offset_axial.rs`, the loop over
`group_by_point`) still takes one point on all their charts first, and parts the
solids only where there is none. Between one solid's near-parallel walls, a point
within ε of them all can stand far along the walls, as far as the other solid
asks: 0.8 mm in the general door, before its cure, by PR 11955's review.

No body is known to reach it here. The door takes no all-planar body, so it needs
a corner kiss between two bodies of round walls with a near-parallel pair of
planes at the corner, and no row builds a kiss of charts that it takes.

Done when the loop asks `touching` as the other two do, with a row of such a kiss.
