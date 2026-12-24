---
id: a-rounded-enclosure-and-its-first-order-charge-hold-one-rounding-twice-at-interval
kind: issue
title: At Interval a Rounded's enclosure and its first-order charge hold the same rounding twice
status: open
opened: 2026-12-13
priority: P3
cost: M
---


At `T = Interval`, `geom_core::Rounded<Interval>`'s `value` is already
an enclosure of the exact operation's result, and its `error` (the
first-order bound of `geom_core::running`, `crates/geom-core/src/running.rs`)
adds the same operation's rounding again. Every bound read off a
`Rounded<Interval>` (`geom::ConicPoly`'s coefficients, jets, extremes)
therefore holds each rounding twice. This predates PR 9150
(`Rounded<Interval>` is on main); the polynomial along a conic made it
the reading of every conic form at `Interval`.

Witness (review 9150 r1, at PR 9150's head `c05cdcbfb4`): `geom_brep`'s
`pcurve_cache::ellipse_lane_rows::an_in_band_cone_section_certifies_through_the_projected_lane`,
nappe `1` at `Interval`, `ε = 1e-12`: the certificate's margin enclosure
misses `ε` by `2.7e-16` and escalates, while nappe `−1` certifies. That
pin was an over-charge edge, not a band edge: since PR 9150's second fix
pass charges the height's pair and the extremes their own chains, the
pose certifies on both nappes and the pin is gone, but the double charge
stands on every `Rounded<Interval>` reading.

What is owed: at an enclosure scalar, `Rounded`'s first-order charge is
the enclosure's own width (or zero), not a second copy of it.

## 2026-12-14: the same first-order charge at `f64`, on `c₂₀ − c₀₂`

`Rounded` charges every operation its rounding even where the operation
is exact, so `ConicPoly::split_second`'s `A = (c₂₀ − c₀₂)/2` carries
`u·a²` from `c₂₀`'s and `c₀₂`'s formation even on an axis-aligned round
conic, where the difference is exactly zero (`polynomial.rs`,
`split_second`). That bound reaches the zero lane's meter: 13 of r1's 14
remaining answer → refusal poses (round ellipses against a sphere at
ε 1e-12, PR 9150's body) refuse on it. On a generic frame the error is
real, not an over-charge: r1 (delta 2 on `8aae2c2c7`) measured the
constant's true error at about a quarter of its bound there. So the
owed fix is the over-charge at exact operations only (a formation known
exact charged nothing), not the generic case.
