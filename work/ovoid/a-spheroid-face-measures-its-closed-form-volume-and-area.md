---
id: a-spheroid-face-measures-its-closed-form-volume-and-area
kind: unit
title: A spheroid face measures inside its certified bound: the closed-form volume, and the area
status: closed
opened: 2026-11-22
closed: 2026-12-26
priority: P0
cost: M
parent: an-ovoid-cannot-be-authored
branch: ovoid/spheroid-measure
pr: 11566
---



Unit 7 of `an-ovoid-cannot-be-authored` (Ev, PR 7289). The bar:
"matches 4/3·π·a²·c inside its certified bound".

## What is true when it is done

- The measure door (`crates/geom-brep/src/props/curved.rs`, and the
  revolution lane `crates/topo/src/props/quad_lane.rs` where the sphere
  is read) has a spheroid arm. A spheroid zone between two latitudes
  has the polynomial volume `π·a²·(h − (z₁³ − z₀³)/(3c²))` over its
  axial extent; a full spheroid is `4/3·π·a²·c`; a wedge is its angle's
  share.
- Every body unit 5 builds measures inside its certified bound: the
  full prolate and oblate spheroids against `4/3·π·a²·c`, the zone
  against the formula above, the wedge, and the lily-shaped meridian
  against Pappus over its meridian.
- The area is inside its certified bound.

## Check first

A spheroid's area has no polynomial form: it reads `asin` (prolate) or
`atanh` (oblate) of the eccentricity, a transcendental the ruling's
"no transcendental" covers for the surface's fields only. Find whether
the measure door's lanes carry a certified enclosure of either at every
lane scalar (the interval transcendentals are their own cargo root,
`interval-transcendentals`). If not, the area reads through the door's
numeric quadrature lane. Which of the two is not ruled: if neither
certifies at `Sym`, **stop and report**.

## Rows and ground

- Changes no other row.
- Crosses SPIRICARM, NEARPOINT and QUAD (`props/curved.rs`,
  `quad_lane.rs`), MEASUREDOOR. Announce on QUAD's log.
- Runs beside units 6, 8 and 9.
- Review: **single (FULL)**: the closed form and its certified bound.
  Difficulty **M**.

- 2026-12-26 — **P0, and ahead of the bodies at rest.** Tier 3's check 7 reads each solid's volume from its faces, and a face that no door measures is `VolumeUncomputable`. So a spheroid body is not at rest until this unit is in, and it goes first, on faces made by test support.
- 2026-12-26 — **The check first, answered.** `Real` has an arctangent and
  an arcsine at every scalar and no logarithm, so the prolate form has an
  enclosure and the oblate one has none. The area is read by neither: by one
  form at every pair of radii (`props::curved::spheroid`'s `mean_stretch`),
  of roots and rational steps with its cut series' remainder bounded
  (`Real::left_out`), which divides by nothing that vanishes at equal radii.
  It is enclosed at `Interval` and at `Sym` over it, and a `Dual` carries its
  derivative through equal radii. The quadrature lane is not used.
- 2026-12-26 — The revolve's own bodies, the lily-shaped meridian against
  Pappus among them, wait on the revolve and go to the lane that lands last.
  Here the bodies are spheres' stretched by test support.
