---
id: the-plane-arm-splits-a-seam-fold-at-1-2-times-the-band-at-1e-12
kind: issue
title: at ε = 1e-12 the plane through the edge splits a fold 1.2 times the band under a seam class, where it certifies at 1e-9 and 1e-6 (cause not isolated)
status: open
opened: 2026-11-30
priority: P2
cost: M
---


## What is so

`injective::margin_reach_rows::a_crease_under_the_carrier_and_under_the_bisecting_plane_decides_alike`
folds a plane face off the floor about their shared edge at
`sin φ = 1.2 · K·ε` over an extent of 1 and asks the pair under a
crease class (the other face's carrier reads the wedge's sine) and
under a seam class (the carrier is barred, and the plane through the
edge reads each face at half the wedge, the two summed). At ε = 1e-9
and 1e-6 both certify. At ε = 1e-12 the crease still certifies and the
seam reads

`Some(Seam) above the band: Split { arm: Departure, shared: Edge(..) }`

in either pair order. Measured on `embed/verdict-read` at `c2286e8e25`
(before its last pass) and on its merged head: the same message on
both. The unit's rows were not run at 1e-12 before, so it is not known
when it began.

The cause is not isolated. Two candidates, neither probed: the sum of
two sines each `0.6 · K·ε` loses its 20% margin to the enclosures'
rounding at that scale; or the plane through a straight edge is built
from headings read off the cells' rectangles
(`the-line-edges-plane-bisects-by-headings-read-off-the-rectangles-middle`),
which at a fold of `1.2e-11` rad are parallel to a rounding.

It refuses a pair that parts by 1.2 times the band: a valid body
refused, not a wrong certificate.

## What it needs

The probe that tells the two apart (the two sines' enclosures and the
plane's normal on that fixture at 1e-12), then the repair on whichever
it names. The row is pinned red at 1e-12 on this file and goes red the
day it passes.
