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

**Measured** with the switch simulated on main at 8a495057fb (PR 11943 in it) and this change, release
with debug assertions on, one box, ε = 1e-9, µs for the whole pair pass. "Asked" is the reader of the
pairs that the boxes do not part, with the lowering and the screen in it. Each span is held throughout
but in the column that says otherwise.

At stored points:

| | `seg` | the reader, every pair | asked |
|---|---|---|---|
| nine lines, `Sym<Interval>` | 172 | 4,557 | 1,736 |
| sixty lines, `f64` | 290 | 8,476 | 367 |
| sixty lines, `Interval` | 1,008 | 34,408 | 1,566 |
| sixty lines, `Sym<Interval>` | 6,315 | 227,009 | 14,378 |
| a star, 68 of whose far pairs have boxes that overlap, `Sym<Interval>` | 9,469 | 233,548 | 26,713 |
| every other side an arc, `Sym<Interval>` | 11,436 | 1,845,526 | 31,966 |

Every pair of these had one answer by both readers.

What holding each span takes off, `Sym<Interval>`, sizes known to a millimetre, of the pairs asked:

| | `seg` | lowered for each pair | held |
|---|---|---|---|
| sixty lines | 5,334 | 36,075 | 28,767 |
| the same, turned by 0.4 rad | 5,457 | 52,249 | 31,229 |
| nine lines | 141 | 4,486 | 3,375 |
| the same, turned | 142 | 6,805 | 3,718 |
| a slot, turned | 113 | 2,013 | 1,271 |
| a D | 24 | 758 | 694 |

So sixty sides are within 1.3 to 2.8 times `seg`'s at stored points, and sixty lines some five to six
times it over a box. **A smaller sketch is not**: more of its pairs are corners. Nine lines are at 10 to 13
times `seg` at a `Sym` point and at 24 to 26 over a box. All are one day's figures on one machine, by scratch
probes that are not kept; of three runs the last is tabled, and a ratio moved by up to a third between them.

Before PR 11943 was in, nine lines were at 11 and 19 to 23 on that box, and a D at some 130 times `seg` where
it is now at 29. Then too, on `editor-core`'s suite, by the lane that measures the switch, without the
held spans, a guided `validate` at `Sym<Interval>` went from 0.10 ms to 0.98 at the median and from
0.8 to 12.7 at the most (460 of them), and the suite itself took 39.2 s for 38.8.

A corner is `a-corner-is-read-by-its-carriers-before-its-spans`.
