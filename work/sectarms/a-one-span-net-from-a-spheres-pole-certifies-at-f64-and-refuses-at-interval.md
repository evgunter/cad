---
id: a-one-span-net-from-a-spheres-pole-certifies-at-f64-and-refuses-at-interval
kind: issue
title: a one-span net from a sphere's pole certifies at f64 and refuses its azimuth period at Interval
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 10689 (2026-12-26). An exact rational meridian that
leaves a sphere's pole, held as a net of one knot span with that end stated
(`SingularEnds`), certifies its image at `f64` and refuses at `Interval` with
`Escalated { check: AzimuthPeriod, margin: Invalid }`: 14 of 14 headings, at
each ε of 1.37e-12, 1e-9 and 1e-6. The same curves with more knots certify at
both scalars (`pcurve_cache::pole_end_rows` holds one at each).

No body reaches it today that is known: a marched arc's net has more than one
span. An edge whose carrier a caller states could.

The likely cause, not checked: the sweep reads `G` near the far end over a cut
whose interval reaches past the span's domain.

## Done when

The one-span nets certify at `Interval`, held by a row of `pole_end_rows`.
