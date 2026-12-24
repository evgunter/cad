---
id: past-the-exact-range-an-interval-belly-and-a-quartics-signs-read-their-plain-enclosure
kind: issue
title: Turned four times, a grazing conic can still refuse at Interval: past the exact expansions' range its belly and a quartic's signs read their plain enclosure
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`Interval::harmonic_belly` and `Interval::quartic_sign_algebra`
(`crates/geom-core/src/interval.rs`) enclose the exact expansions where
every input is a stated point whose digits the expansions keep, and answer
the plain enclosure elsewhere. A frame turned several times by quarter turns
leaves that range
(`work/oneround/an-exact-reading-is-poison-where-a-turned-frames-digits-run-under-the-least-f64.md`).
The plain enclosure is sound, and it is as wide as the curve's size makes
it. So a conic that grazes a plane, turned four times, can refuse at
`Interval` where `f64` decides. No body was built that does.

**What would close it.** For stated points past the range, enclose the
`Dyadic` terms that `f64` reads there (`exact::harmonic_belly_past`,
`exact::quartic_sign_algebra_past`): `Dyadic::bounds` is outward already.
A few lines each. A frame lifted from `f64` states enclosures and not
points, so it is not reached by this
(`work/germ/a-lifted-frames-interval-belly-reads-the-plain-enclosure.md`).
