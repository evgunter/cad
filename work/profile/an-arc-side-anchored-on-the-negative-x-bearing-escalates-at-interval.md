---
id: an-arc-side-anchored-on-the-negative-x-bearing-escalates-at-interval
kind: issue
title: A fillet's arc side whose anchor lies due -x of its centre escalates at Interval where f64 builds
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Reported by PR 10802's fix pass, which met it while choosing a scene. Not
traced further, and not run by whoever filed this.

`path::arc_fillet`'s `advance_gate` reads a circular side's travel through
`about`, the bearing of a point from the centre, which is an `atan2` with
its cut on the negative x axis. Where the side's anchor lies there, an
interval bearing covers both ends of the cut, the travel is not read, and
the gate escalates:

```
At(0,0) Toward(1,0) ArcFillet { End(-1, 1), 0.2 } Toward(0,-1)
FarEndTo(x,-1) LineTo(3,-1) LineTo(3,-0.01) LineTo(Start)
```

The side's centre is `(0, 1)`, so `p` is due −x of it. At `f64` it builds
for `x` about 0, and at `Interval` it escalates for each of those `x`.
With `p` at 4.5 rad round the same circle, the lane's row builds at both.

`IncomingSide::run_short_of_full` reads an angle between two spokes as one
`atan2` of their cross and versine, with no cut inside a turn. A travel
read off the two spokes in the same way, and not as a difference of two
bearings, would have its cut half a turn from the anchor and nowhere else.
It meets
`an-arc-side-sweeping-half-a-turn-or-more-to-its-corner-is-refused-as-behind`,
which changes the same reading.
