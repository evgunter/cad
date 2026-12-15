---
id: a-blend-station-at-an-edge-midpoint-on-a-trimline-circles-axis-has-no-row
kind: issue
title: sweep's station refuses an edge midpoint on its trimline circle's axis, and no row builds a link that reaches it
status: open
opened: 2026-12-14
priority: P3
cost: E
---


Found by the review of PR 9222 (`conic/axis-nearest`, 2026-12-14).

`sweep` `blend/reach.rs` `station` refuses (`disagrees`, naming the
axis) where a link's edge midpoint lies on a trimline circle's axis,
since every point of the circle is then its foot. `foot_rows` holds
`foot_on` and the refusal it returns. **No row drives `station` itself
there.** The case needs a link whose trimline circle is not coaxial
with its edge, with the edge midpoint on the trimline's axis, and no
door is known to build one. On a tilted frame, `f64` would read a foot
at a noise angle where the box lane refuses, which is
`work/ovoid/a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame.md`'s
reading here.
