---
id: a-cylinder-wall-reads-its-vector-area-at-the-axis-origins-radial-lever
kind: issue
title: A cylinder wall's closed form sums its vector area about the axis origin, a radius from the wall, so a turned wall of a large bulge misses with pad 0
status: closed
opened: 2026-10-19
priority: P1
cost: M
branch: nearpoint/cylinder-shape
closed: 2026-12-24
---


Found by PR 5185's review (`cleave/rigid-turn-sliver-volume`), which
measured it; that PR's own sweep missed it because it measured only the
lever ALONG the axis (an origin far up the axis, 3e-14), not the one
across it.

## What

`geom_brep::props::curved::cylinder_face` takes the flux as
`R²·chart.area + origin·A⃗`, with `A⃗ = loop_vector_area(edges, origin)`
summed about the axis origin. That point stands `R` from the wall, so
on a wall that is a thin strip of a large cylinder every term of `A⃗` is
`R`-sized and they cancel to the wall's, carrying their rounding at `R`
into a closed form whose pad is zero. At rest the rounding lies in the
directions the dot product with `origin` drops; a rigid turn moves it
off. Same shape as the conic arc's centre lever (fixed in PR 5185) and
`a-cone-wall-far-from-its-apex-measures-its-rounding-at-the-apex-lever`.

## Witness (the review's)

A unit prism with one bulged sketch edge (an arc of radius set by the
bulge), turned rigidly; the body validates and `mass_properties` returns
`Ok` with pad 0:

| bulge | radius | volume miss | against ε·A |
|---|---|---|---|
| 1e-3 | 250 m (inside D4's 1 km box) | 1.4e-11 | 2.4× at ε = 1e-12 |
| 1e-4 | 2.5 km | 3.5e-8 | 5.8× at ε = 1e-9 |
| 2e-5 | 12.5 km | 4.3e-6 | |

## Priority

A wrong `Ok` with pad 0 on a body inside the box is P1 by the bands
(`work/README.md`), which is what this row is filed at; FLUXTAIL owns
the final call. The cure has to respect what a loop's in-band gaps mean
(the cone row's keel constraint applies: summing about a point of the
loop moved `a_curved_keel_in_the_plane` at 1e-6 for the cone).

## Closed (NEARPOINT, 2026-12-24)

PR 9570 merged (`d9347ca7ce`). Re-measured on main `42074334802`: the bulged prism, turned and moved three ways, returns `Ok` with pad 0. Its miss is 6.7e-16 to 8.7e-15 at bulge 1e-3 (was 1.4e-11), 2.1e-14 to 2.7e-13 at 1e-4 (was 3.5e-8), and 5.7e-13 to 2.0e-12 at 2e-5 (was 4.3e-6). These are the same at ε 1e-12, 1e-9 and 1e-6. Pinned by `sweep` `a_turned_prism_with_a_flat_bulge_keeps_its_volume`. That test skips every bulge below ε 1e-9, although the 1e-3 prism builds at 1e-12, so it never runs the headline case. The probe did: 8.7e-15 against ε·A = 6e-12.
