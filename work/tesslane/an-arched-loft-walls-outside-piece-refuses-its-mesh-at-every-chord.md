---
id: an-arched-loft-walls-outside-piece-refuses-its-mesh-at-every-chord
kind: issue
title: A union that leaves a strip of an arched loft wall outside a cylinder builds valid and refuses its mesh CertificateExceeded at every chord, the bound about twice the request
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found beside a measurement of rims in band (SECTARMS), on main `261d6812d4c`
at ε 1e-9. Not traced.

## The body

A quarter-sector loft over a cylinder of radius 0.225 m. Its curved wall is
skinned at degree 2 through three arcs of about 80° about the cylinder's axis,
of radius 0.225, 0.226 and 0.219 m at z = 0, 0.015 and 0.03 m. So its bottom
rim lies on the cylinder, it arches 1 mm out, and it crosses back in higher up.
Loft ∪ cylinder (both orders) and loft ∖ cylinder build, with the right volume
and tier 3′, and keep the strip of that wall between the rim and the crossing.

## What the mesh does

`mesh::tessellate` refuses all three at every chord tried:

| δ (m) | loft ∪ cylinder, the wall's bound (m) |
|---|---|
| 2e-2, 1e-2 | `ChordLensUncut`, on the cylinder's face |
| 5e-3 | 9.55e-3 |
| 2e-3 | 3.97e-3 |
| 1e-3 | 1.99e-3 |
| 5e-4 | 1.02e-3 |
| 2e-4 | 4.33e-4 |
| 1e-4 | 2.14e-4 |

The bound is on the spline wall (`CertificateExceeded`) and stays near twice
the request, so no finer chord helps. loft ∖ cylinder reads the same bounds,
and 1.74e-2 and 2.99e-2 at 1e-2 and 2e-2. The intersections, which keep the
wall's other piece, mesh at every chord here, and cylinder ∖ loft at every one
but 2e-2 (`ChordLensUncut`).

## Where to look

A strip between two trim edges a few steps apart, curved along both: the
correction may have no point to lay there, as beside a crease in
`a-trim-edge-close-beside-a-crease-leaves-it-no-mesh-point`. A guess.
