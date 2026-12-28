---
id: a-flared-rod-splits-past-three-micrometres-on-second-order-readings
kind: issue
title: A flared rod's box is split past ±3e-6 on readings that are second order in the radius it shares with the flare
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**The document** is `a-flares-rim-over-a-boxed-radius-refuses-its-touch-hull-though-its-gap-is-an-identity`'s:
a rod of radius `r = 1 ± h` and length 2, and a 60° flare of tube radius 0.5 from its rim, at
`Sym<Interval>`, ε 1e-9. Its touch no longer stops it. What does is second order in `h`, so
splitting settles it, at a price.

**The price.** One leaf holds the box to `h` = 3.1e-6 and none from 3.9e-6 (measured, about the
nominal). A drive over ±1e-4 certifies whole in 32 leaves. Over ±1e-3 that makes 512 leaves
(reckoned from the leaf's width, not driven), at about 17 s a leaf at `opt-level` 1.

**What stops, by width.** Each builds at `f64`.

| `h` | what | reading |
|---|---|---|
| from 3.9e-6 | the union builds and leaves readings open, so no leaf certifies | `EndRunRead::Off` ±1.104e-9 and `SpanRead::EndChord` [0, 1.104e-9] at 4e-6, 2.696e-9 at 6.25e-6: `69·h²`. `WindowRead::Gap` beside them |
| 1e-5 | the union refuses | `RimWedgeRead::CoverPlace` [0, 1.00003e-9] |
| 2e-5 | the flare's revolve refuses | `EnvelopeRead::Envelope` [0, 1.448e-9] |
| 3e-5 | the same | `CertifyRead::OnSurface1` ±1.80e-9 |
| 1e-4, 1e-3, 1e-2 | the same | a surface residual, ±8.00e-9, ±8.00e-7, ±8.05e-5: `0.8·h²` |

**The expressions**, `s` the radius's symbol:

- `CoverPlace`: `√2·√((1 + s)²·(1 − cos 2π))`, the chord between a closed cut's two ends. `cos 2π`
  is an atom, so the form is not zero.
- `Envelope`: `√(a² + b²)`, `a` and `b` two frozen atoms.
- `OnSurface1`: the torus's residual at a point of its own rim, `(c² − m² + (|1 + s| − s − (R − r) − 1)²)/2m`,
  the last square frozen. These are the two causes that the touch had: the circle's radius read
  as the root `|r|`, and a constant past the tier's 256-bit coefficients
  (`the-default-ladder-has-no-wider-ring-to-try` widens those). Here the number decides, so the
  residual stops only where its second order passes ε.

- `EndRunRead::Off`, a run's end at a point turned by twice an arcsine: `r·sin(atan2(|r|, 0) ± 2·asin √½)`.
- `SpanRead::EndChord`, of the same points: `√2·r·√(1 − cos(−atan2(|r|, 0) + 2·asin √½))`, and the
  same a turn further on.
- `WindowRead::Gap`: linear in the same angles, inside a min and a max.

The first two are what `a-point-at-twice-an-arcsine-reads-off-its-plane-by-the-square-of-the-box`
cures, by hand: no run has shown it. `Gap` it does not cure.

**Closes when** a drive over `r = 1 ± 1e-3` certifies whole in under 100 leaves.
