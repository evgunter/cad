---
id: a-blend-stations-torus-spine-refusal-on-its-axis-has-no-row
kind: issue
title: sweep's station refuses a torus spine whose foot is every point (on its axis), and no row reaches it: the mutant that turns it back into a chamfer station survives
status: open
opened: 2026-12-14
priority: P3
cost: E
---


Found by the review of PR 9222 (`conic/axis-nearest`, 2026-12-14).

**What is refused.** `sweep` `blend/reach.rs` `station` reads a torus
band's spine point as `foot_on(&spine, p, at)?`, with `spine` the
torus's major circle. Where the station's edge point lies on that
circle's axis, every point of the spine is its foot
(`Nearest::Every`), and the station now refuses (`disagrees`). Before
PR 9222 this arm was an `Option`. Had it ever been `None`, the
station would have read as a chamfer's (no ball, `c = None`).

**The surviving mutant.** Reverting the arm to `.ok()` (a chamfer
station on the axis) survives every row. A row that kills it needs a
torus band whose station point lies on its spine's axis: a spine of
radius zero, or a link whose edge point is not on its band's spine
circle. No door is known to build either. The kill would
hand-build a `Link` whose blend surface is such a torus and call
`station`.
