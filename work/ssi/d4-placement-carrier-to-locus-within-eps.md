---
id: d4-placement-carrier-to-locus-within-eps
kind: issue
title: D4 placement: a certified edge's carrier may lie up to 2·residual/margin (to 10^4 ε) from the locus, not within ε of it
status: open
opened: 2026-10-04
priority: P2
cost: H
design: true
---


## Found (PR 4012's design, both designers; filed by the limb-3 lane, 2026-10-04)

C2's limbs 1 and 2 bound the carrier's residual against each surface
(`|S(P(t)) − C(t)|`, `crates/geom-brep/README.md` ~284), and limb 3
proves the tube's chain holds one arc spanning the carrier. Nothing
bounds the carrier's distance to that arc. Near a tangential crossing it
is about `2·residual / margin`, the margin being limb 3's transversality
`sin θ`. At the lane's smallest certified margins that reaches about
10⁴ ε, while D4 reads an edge's placement as within ε of the locus.

Executed on PR 4012 (`crates/geom-brep/tests/ssi_limb3_one_arc.rs`,
probed, not a row): `z = 0.01x + h(y)`, `h = −2ε·y(1 − y)`, against
`z = 0`, with the carrier along `x = 0`. The carrier lies within ε of
both surfaces, and the one arc lies about 50ε inside. The edge
certifies.

## Design question

Should C2 state the carrier-to-locus distance, as limb 2's displacement
divided by the margin and refused past ε (or past a named multiple of
ε)? Or should D4 read an edge's placement as "within residual of both
surfaces"? Either way one of the two texts moves, so this is a design
fork for Ev.

## Answered for rows (PR 9337's ruling, built on `sectarms/rimzero`)

For one carrier shape, a side row of a spline wall's domain against an
implicit partner, Ev ruled on PR 9337 how D4 places it: the row is the
edge where its distance from the partner is decided Zero, the wall's
slope across it is one-signed with a margin, and no exact branch of the
pair reads apart from it (C2's structural paragraph,
`crates/geom-brep/README.md`). So for rows D4 reads the edge's placement
as within ε of both surfaces, with no exact branch beside it that the
band cannot read apart: the boundary pass refuses
`SsiError::SideCoincidence` where the least cover distance beside the
row, an upper bound on how far its zero set lies from it, is in band.
Where that bound is past the band nothing certifies the branch apart:
the pass leaves the side to its own roots, and the body does not
build. Run by PR 9418's review (a flared loft of slope 0.01, the brick
`0.2ε` and `0.5ε` above its rim, the branch 20ε and 50ε inside), both
unions refuse at the join, typed
(`Join(BooleanJoin(Euler(DescriptionUncertified{Minted,
ResidualExceeded{EndpointStart}})))`), the same on the base. The
executed probe above (`h = −2ε·y(1 − y)` on a wall of slope 0.01, its
arc about 50ε inside) is that case.
For every other carrier the question stands.

## A region's exclusion zone is measured in chart units (PR 9418's re-review)

A `Side` region (`Pass::side_region`, `crates/geom-brep/src/ssi/boundary.rs`)
excludes zeros only over its strip, and that strip is measured in chart
units, not as metres in space. Both region arms are affected:

- the clear arm's strip of a side decided Zero, kept only at a rung of
  radius `r ≥ Kε`;
- the cover arm's `Within`, reported at any rung, the 8ε floor rung
  included.

`ChartSpeeds::pad` turns `r` into the chart depth `r / s_sup`, using the
sup speed over the whole domain (`crates/geom-brep/src/ssi/enclose.rs:1411`).
So the strip lies inside the side's `r`-neighbourhood along the wall; it
does not contain that neighbourhood. A wall point just past the strip is
certified only `r · (s_inf / s_sup)` from the side along its iso-line.
Nothing is said about the wall coming back near the side in space. So
`r ≥ Kε` proves "no zero within Kε of the side" in 3D only on a wall
whose speed across the side is uniform (a ruled loft is one).

In practice the classifying rung is the widest rung whose slope across
the side is one-signed. That rung is extent-scale, far wider than the
band. A gap therefore needs the wall's slope across the rim to turn
within about `ρ · Kε` of the rim, where `ρ = s_sup / s_inf` is the speed
ratio: a feature at the band's scale. The re-review could not build a
valid operand like that at sane extent. No wrong body has been built.

The corner arm's clear cell has the same shape. A corner decided Zero
whose cell is clear is a `Corner` region of reach ε
(`Pass::corner_class`), and it has no `radius ≥ Kε` guard like the side
arm's. A `Corner` region carries no row (`NoCarrier::WallRegion`), so
nothing is built from it as an edge. Whether the missing guard matters
is unsure; the re-review could not make it matter.

## A Boolean refuses on it: a rod by a cone's rim (2026-12-24)

Measured at a carried chord's mint, on
`work/sectcone/a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description.md`'s
pose: a cone of half-angle `atan ½` and base radius 1, and a rod of radius
0.2 along `z`, tangent to its side from inside `10⁻³` within the base rim.
The section is marched, and a chord of it ends at the vertex where the
rim crosses the rod's wall, `2.87·10⁻³` from the tangency, where the two
walls cross at a sine of `6.06·10⁻³`. The vertex is right to `8·10⁻¹⁴`,
and the chord's end is its foot on the marched carrier:

| ε | operand first | vertex to carrier | along the carrier | the same, times the sine |
|---|---|---|---|---|
| 1e-9 | cone | 1.536e-8 | 1e-17 | 9.3e-11 |
| 1e-9 | rod | 1.088e-9 | not read | 6.6e-12 |
| 1e-10 | cone | 1.460e-9 | 5e-19 | 8.8e-12 |
| 1e-10 | rod | 1.979e-9 | 8e-19 | 1.2e-11 |

So a carrier well within ε of both surfaces stands up to `15ε` off the
curve they meet in, and the end pin, which reads the distance to the
curve's own vertex, refuses it as the kernel's fault. ε over the sine is
`165ε` here, so the certificate allows far more than was seen. Every
other reader of the carrier as the curve sees the same number. Past the
rim by `2·10⁻³` the sine at the like vertex is `1.22·10⁻²`, and the pose
refuses the same way.

Beside the two answers above there is a third, for a chord alone: pass the
carrier through the vertices its chords end at. It settles the pin and not
the placement between.

**PR 9607 does not change this stop** (read, not run): it settles a marched
state to 1% of ε, where the state may stand at ε today, but refinement still
stops where limbs 1 and 2 pass, at ε of each surface. The states it tightens
are the samples, so it may shrink the miss at one, and bounds none.

PR 11224 (2026-12-27) halves a branch's samples until their cubic follows
the section between them, and the pose builds in all six runs at 1e-9:
`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`
`a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band`. No
certificate asks it of a carrier, which is what this row is for.
