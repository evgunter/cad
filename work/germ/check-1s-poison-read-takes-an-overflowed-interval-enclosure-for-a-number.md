---
id: check-1s-poison-read-takes-an-overflowed-interval-enclosure-for-a-number
kind: issue
title: Check 1's poison read takes an Interval enclosure whose upper end overflowed for a number
status: open
opened: 2026-12-04
priority: P3
cost: E
---


Filed by GERM's `[sizes]` S7 lane (`germ/sizes-s7`, PR 8230) at its
review's ask: the blind spot was carried by
`the-tube-and-radius-guards-decide-on-the-band-where-check-1-reads-lo`,
which S7 closed.

## Measured

Tier 3's check 1 reads a stored datum's poison through
`geom_core::is_finite_length` (`topo::validate`'s `datum_is_number`,
`is_finite_point`, `is_direction`), which reads the value channel. At
`Interval` that is `x − x`, and an enclosure whose upper end overflowed
(`[MAX, ∞]`) has a finite width-poison reading and answers finite,
where the same computation at `f64` is `∞` and is refused.

What S7 left it reading: a surface's and a carrier's points (origin,
apex, center), directions (normal, axis, `u_ref`, a line's `dir`), and
a spiric's `Offset`. Every radius and size is held by its type and
walked as `DatumValue::Held`, decided bounded by its mint
(`geom_core::Size`, whose finiteness read is `Real::is_bounded`).

A datum stored from `f64` reaches the interval scalar through
`Interval::from_f64` (NaN and `±∞` become NaI, which is refused), so
the gap bites only a datum computed at interval type.

## What a fix has to supply

The read through `Real::is_bounded`, as the size mint reads finiteness,
with a row at `Interval` on a point and a direction whose upper end is
`∞`; or an argument, by producer, that no interval-type producer stores
such a datum.
