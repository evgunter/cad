---
id: a-boxed-wedge-drops-its-plane-where-a-point-may-stand-over-it
kind: issue
title: Over a box a link's wedge drops its plane where the point may stand over it, and an offset misses a member
status: dispatched
opened: 2026-12-27
priority: P0
cost: M
branch: boxfinish/a-boxed-wedge-keeps-its-plane
---


`Link::wedge` (`crates/topo/src/link.rs`) reads a point's distance from a wedge as its plane's where the point stands
over it, and as its two rays' elsewhere. Where the side of a ray reads zero or undecided and the point is decidedly
behind the apex along that ray, it answers `Some(false)`, off the wedge, and the plane is dropped. Its reason is that
such a reading puts the point within the band of the ray's line. That holds of a point, and not of an enclosure, whose
undecided side may be any width: where the wedge is wider than a right angle a member can still stand over it.

**Measured by the review of PR 11849** (2026-12-27, on 931f935483b; the function is main's). `Link::offset` over boxes
of point and body, members drawn, cones with vertices and with edges:

| | read | miss | with the cure |
|---|---|---|---|
| vertex cones, two seeds | 55,905 and 55,839 | 15 and 16 | 0 of 56,244 and 0 of 56,237 |
| edge links | 47,318 | 34 | 0 of 47,553 |

One reads `[0.5245, 0.5498]` where a member is at 0.2142. `Link::lowest_on` reads through it too: the high end of one
box stands 5.3e-4 under a member. By the review's argument it takes a wide box or a wedge near a straight angle.

**Why P0.** An edge reads a vertex by `offset`, so by reading a gap can be false by this. No document is known to
reach it, and none has been looked for.

**The cure tried**: `None`, either piece, where the side is undecided. Decided zero keeps today's answer.

**Done when** rows at an edge's link hold it for `offset` and for a gap, and a document has been looked for.
