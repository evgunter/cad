---
id: the-plane-instance-costs-a-profile-many-times-what-seg-does
kind: issue
title: The plane instance costs a profile's pair pass 12 to 80 times what seg costs, most of it on pairs far apart
status: closed
opened: 2026-12-24
closed: 2026-12-27
priority: P1
cost: M
branch: ovoid/revolve-spheroid
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`), `seg` being `profile::seg`'s pair reader.

**Measured** on one machine, µs for each pair, optimised with debug assertions
on (`seg` / the instance):

| pairs of | `f64` | `Interval` | `Sym<Interval>` |
|---|---|---|---|
| a profile of nine sides | 0.15 / 4.8 | 1.8 / 25 | 22 / 255 |
| a profile of sixty sides (1,770 pairs) | 0.09 / 7.3 | 0.88 / 48 | 46 / 715 |
| the reach fuzz (near the band's edge) | 0.44 / 15 | 3.8 / 141 | 122 / 4,340 |

So the sixty sides take 13 ms at `f64`, 85 ms at `Interval` and 1.3 s at
`Sym<Interval>`, where `seg` takes 0.2, 1.6 and 81 ms.

Nearly all of a large profile's pairs are far apart, and `seg` reads those
first and cheaply (`gaps_apart`). The instance reads the ends, the pose and the
roots. A test of the two spans' covers before any of that would take most of
it off.

**Closes when** the pair pass of the sixty sides through the instance is within
a few times `seg`'s at each scalar, or a measurement on a real document says
that it need not be.

## Closed on 2026-12-27

The table above is the reader asked of every pair. The pass has a screen since
(`meeting::Lowered`, `SpanRegion::parts_from`): two segments whose boxes stand
past the escalation of each other are not read. It covers the pairs with an
ellipse arc, and the switch turns it on for all. Each segment is now lowered to
its span once, held there, and no longer once for every pair that it is in.

**Measured** with the switch simulated on 5016b6549a and this change, release
with debug assertions on, one box, ε = 1e-9, µs for the whole pair pass.

Sixty sides at stored points, **before each span was held**, so these are upper bounds on what
lands:

| | `seg` | the reader, no screen | with the screen |
|---|---|---|---|
| lines, `f64` | 249 | 7,236 | 268 |
| lines, `Interval` | 867 | 31,433 | 1,142 |
| lines, `Sym<Interval>` | 6,416 | 331,685 | 12,992 |
| a star, 68 of whose far pairs have boxes that overlap, `Sym<Interval>` | 9,327 | 311,338 | 20,646 |
| every other side an arc, `Sym<Interval>` | 19,137 | 1,867,382 | 37,020 |

Every pair of these had one answer by both readers.

What holding each span takes off, `Sym<Interval>`, sizes known to a millimetre:

| | `seg` | lowered for each pair | held |
|---|---|---|---|
| sixty lines | 5,158 | 28,156 | 21,121 |
| the same, turned by 0.4 rad | 5,252 | 39,295 | 20,777 |
| nine lines | 119 | 3,297 | 2,349 |
| the same, turned | 120 | 5,020 | 2,524 |
| a slot, turned | 96 | 1,685 | 1,082 |
| a D | 17 | 2,689 | 2,566 |

So sixty sides are within 1.1 to 2.2 times `seg`'s at stored points, and sixty lines four times it
over a box. **A smaller sketch is not**: more of its pairs are corners. The review's own run has 24 sides,
every third an arc, at 4.9 times `seg` at a `Sym` point and 7.7 to 9.6 over a box, and nine lines at 12
and 19 to 23. All are one day's figures on one machine, taken by scratch probes that are not kept. On
`editor-core`'s suite, by the lane that measures the switch, without the held spans, a
guided `validate` at `Sym<Interval>` goes from 0.10 ms to 0.98 at the median and from
0.8 to 12.7 at the most (460 of them). The suite itself takes 39.2 s for 38.8.

A corner is `a-corner-is-read-by-its-carriers-before-its-spans`.
