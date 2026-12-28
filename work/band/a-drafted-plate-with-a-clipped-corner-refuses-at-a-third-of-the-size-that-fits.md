---
id: a-drafted-plate-with-a-clipped-corner-refuses-at-a-third-of-the-size-that-fits
kind: issue
title: "blend: a drafted plate with a clipped corner refuses its whole rim at a third of the size that fits"
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [a-rim-with-a-short-side-refuses-at-a-third-of-the-size-that-fits]
---

A 2 by 2 plate with one corner clipped by 0.4, its sides drafted by 0.02 for
each unit of depth and the clip upright, its whole top rim filleted or
chamfered. It builds at 0.2 of the size at which the face closes and refuses
from 0.3 on, as two bands of the request that cannot be told apart. The same
plate with upright sides builds to 0.97 of it. Found by the review of PR
11308, and the same before it.

**The cause.** Where the walls lean unequally the two bands' feet on the third
edge stand apart, and the corner is an overrun and not a mitre. There a band's
window still runs on past the corner by its section's whole run along the
other wall (`reach::straight_reach`, `run`), which is long at a blunt corner.
At a mitre it ends in the mitre's plane.

**What would close it**: the overrun's own end. The near band ends in the
mitre's plane, and the far one runs on past it only between that plane and the
near wall, down to its foot on the third edge
([`band_end::Overrun`](../../crates/sweep/src/blend/band_end.rs)).

## Read 2026-12-26 (nothing run)

Which of the two bands keeps the long run: both. In `reach::straight_reach` the
arm that ends a band in the mitre's plane is taken only where
`t.overrun().is_none()`, and that asks about the turn, not about which band of
it this link is. So at an overrun the near band, which by this row ends in the
mitre's plane, also gets `reach * |n × τ| / along` and no plane. The near
band's half could be tried by itself: the plane is built there from
`t.meet.crossing` and `t.foot`, and whether `t.foot` is the mitre's end or the
far band's foot at an overrun was not read.
