---
id: some-closed-rims-refuse-at-interval-at-eps-1e-12
kind: issue
title: Some closed rims' chamfers refuse at Interval at ε = 1e-12, with no rim beside them
status: open
opened: 2026-12-24
---

Found by the annulus-beside-mixed lane (2026-12-24), at the 1e-12 row of
`band_rims_sharing_a_face`. No shared face is involved: each rim refuses
by itself, and each builds at `f64`, and at `Interval` at ε = 1e-9.

**Measured** at `Interval` at ε = 1e-12, size 0.1:

| Rim, chamfered | Refusal |
|---|---|
| the top of a two-arc cylinder, radius 0.8 | `NotFinished`: a `Pcurve` finding, `Escalated { check: Envelope }`, margin in `[0, 1.06e-12]` |
| the base and the top of a boss of that radius | the same, to 1.40e-12 and 1.15e-12 |
| a counterbore's step, at least one of its two rims | the same, to 1.53e-12 |
| the top of a three-arc disc, radius 1.27, 0.5 thick | `Op`, "surgery contact edge": `Escalated { check: SurfaceResidual }` |

A rim with a round corner does the same, filleted at size 0.1 at ε = 2e-12
(measured 2026-12-25, `band_round_turn`): the half disc of radius 1 refuses
`NotFinished` on two undecided face boundaries, and the lens of two arcs
escalates its contact reading, its enclosure `[0, 2.07e-12]`.

The top of a cylinder of radius 0.5 builds. The disc's top refuses
filleted too, on the seam that
`work/embedsmooth/a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12.md`
holds (`SeamUnspanned`).

So the enclosures at these radii are a little wider than the band. Which
terms carry the width is not measured. The mixed rim's own refusal there is
`every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12`.

**At the tree's least ε since** (1.37e-12, `.config/least-eps`) the pairs'
chamfers refuse, at `f64` they still build, and the disc's top still
refuses filleted alone. That disc's top and the window's rim filleted in
one call build there, though, and certify. Why the join reads the seam in
the one body and not in the other is not measured.

**What it leaves out.** `band_rims_sharing_a_face::left_out` stands a pair
down where the pair refuses and one of its rims refuses alone; a pair that
builds is held to every check that does not need the two calls. So at
`Interval` at the least ε no chamfer pair is asserted: not the boss, the
counterbore's step, the disc of radius 1.5 with the rounded window through
it, the boss over the lug, nor the discs of the tight rows.
