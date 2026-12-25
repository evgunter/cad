---
id: a-flares-rim-over-a-boxed-radius-refuses-its-touch-hull-though-its-gap-is-an-identity
kind: issue
title: A rod unioned with a flare refuses its shared rim's touch hull over a box of 1e-10 in the radius, though the radius cancels from the gap
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**The document.** A rod of radius `r = 1 ± h` and length 2, unioned with a 60° flare of tube
radius 0.5 that starts on the rod's rim, evaluated at `Sym<Interval>`, shipped rules, ε 1e-9.
It builds at `f64`. With the rod's length boxed in place of its radius, the union builds up to
`h` = 0.1.

| `h` | over the box |
|---|---|
| 1e-11 | builds |
| 1e-10, 1e-9, 3e-9, 1e-8, 1e-7, 1e-6, 1e-5 | the union refuses `EdgeUndescribed` on edge `1v3`: `CertCheck::TangentHull`, `CertifyRead::TangentGapHullSup`, margin about `±13·h` |
| 2e-5 and wider (to 1e-3) | the flare's own revolve refuses first, see below |

**The edge** is the shared rim: the circle of radius `r` at the rod's top, between the flare's
torus (ring radius `r + 0.5`, tube radius 0.5) and the rod's cylinder.

**The rim's place is not read from two sources.** The circle's radius and the cylinder's are one
value (one node), and the cylinder's residual along the circle is the zero form. The torus is the
one operand whose residual is not. Its arc starts at the rim's point, and the arc's centre and
radius are formed from its ends and its bulge.

**The gap is an identity in `r` that the form does not see.** `profile`'s `lower_arc` states it:
an arc's end stands off its centre by its radius, an identity of rational functions. Read at
`h` = 1e-6, `R`, `m` and `c` the torus's ring radius, tube radius and centre height:

| quantity | as an enclosure | by the symbolic tier's own number | as a zero form |
|---|---|---|---|
| `(R − r)² + c² − m²` | ±5.5e-6 | ±1.8e-15 | not reached |
| `c` | ±2.6e-6 | ±6.5e-16 | not reached |
| the torus's residual on the circle | ±5.5e-6 | ±2.0e-12 | not reached |
| the cylinder's residual on the circle | ±2.0e-6 | | reached |

So the first-order width cancels in the tier, and what is left is rounding, with a term of
about `2h²` from the circle's own point.

**Two readers of one distance take different evidence.** Just before the touch, limb 2 passes on
this same torus: `within_band` decides the closed residual, by the tier's number. The touch
(`geom_brep::edge_nurbs::tangent_touch_limb`) takes the raw enclosure or an exact zero form, and
nothing between. PR 9656 gave it the zero form, which cures a plane and a fillet's cylinder
(`a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door`).

**Not measured:** why the form of `(R − r)² + c² − m²` is not zero (a rounded constant, or a root
or a budget that stops the reduction).

**A second stop, at wider boxes.** From `h` = 2e-5 the flare's revolve refuses alone:
`EnvelopeRead::Envelope` at 2e-5 (1.4e-9), `CertifyRead::OnSurface1` or `OnSurface2` at 3e-5 (1.8e-9),
5e-5 (2.0e-9) and 1e-4 (8.0e-9), `OnSurface2` at 1e-3 (8.0e-7). At one edge the width goes as
`0.8·h²`: it is the second-order term, and splitting the box by ten divides it by a hundred.

**Closes when** the document builds over `r = 1 ± h` at `h` = 1e-6, and at each wider `h` where the
flare alone builds.
