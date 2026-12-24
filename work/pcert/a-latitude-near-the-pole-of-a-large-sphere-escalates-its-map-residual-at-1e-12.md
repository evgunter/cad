---
id: a-latitude-near-the-pole-of-a-large-sphere-escalates-its-map-residual-at-1e-12
kind: issue
title: A cap's rim 3 cm from the chart pole of a 50 m ball escalates its map residual at ε = 1e-12, so the cut refuses the body
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## What

The ball of radius 50 m about the origin, poled along `z`, cut by the slab
above `z = 50 − h`. The cut's rim is a latitude of radius `ρ = √(h(2R −
h))` about the chart's pole. At `ε = 1e-12` and `h = 1e-5` (`ρ = 3.2 cm`)
the intersection refuses:

```
ResultInvalid { NotFinished { Pcurve { Certify { error: Escalated {
    check: MapResidual, sample: 0, margin 4.217e-12,
    band { zero: 1e-12, escalate: 1e-11 } } } } } }
```

(`EnvelopeRead`'s map residual, `geom-brep/src/pcurve_cache`.) It is a
loud refusal of a cap that is `1e7` ε high.

That is a reading from when the rows still ran at `1e-12`. The least ε is
now `1.37e-12` (`.config/least-eps`), and the margin is inside its band as
well.

| `h` on the 50 m ball | rim | poled along the slab's normal | poled across it |
|---|---|---|---|
| 1e-2 to 1e-4 | 1 m to 10 cm | builds | builds |
| 1e-5 | 3.2 cm | refuses | builds |

The refusal is the chart's and not the cap's: the same cap builds with
the pole elsewhere. The place of a point near the pole is `R·cos v`, and
`v` rounds there by about `u·R/ρ`, so the latitude's stored level stands
off its circle by up to `u·R²/ρ = 1.8e-11`, past the band.
That arithmetic is a reading of the numbers and was not traced through
the certificate.

`near-pole-sphere-parallel-escalates-at-map-residual` is the same check
at a radius the band itself cannot separate from the pole. Here the rim
is `3e10` ε from it.

## Where it is pinned

`sweep/tests/a_thin_cap_keeps_its_digits.rs` leaves that one pose out at
the least ε (`each_height`) and reads the cap everywhere else.

## Done when

The cap builds at the least ε and `each_height` no longer leaves it out.

Found by NEARPOINT's sphere lane, PR 10193.
