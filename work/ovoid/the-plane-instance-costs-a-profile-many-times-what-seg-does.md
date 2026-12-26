---
id: the-plane-instance-costs-a-profile-many-times-what-seg-does
kind: issue
title: The plane instance costs a profile's pair pass 12 to 80 times what seg costs, most of it on pairs far apart
status: open
opened: 2026-12-24
priority: P1
cost: M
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
