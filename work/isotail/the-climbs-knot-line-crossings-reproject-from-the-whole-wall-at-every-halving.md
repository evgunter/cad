---
id: the-climbs-knot-line-crossings-reproject-from-the-whole-wall-at-every-halving
kind: issue
title: general_chart_image's knot-line crossings run the whole-wall projection at every halving: about 35 s a rim at opt 1 on a 62 x 35 fitted wall, now on the plane lane's every certify
status: open
opened: 2026-12-10
priority: P2
cost: M
---

Filed by SSIEDGE's `ssiedge/plane-lane-climb`, which switched the plane
× NURBS lane (`edge_nurbs::residual_nurbs_limbs`, `Partner::Plane`) to
`general_chart_image`.

## Measured

`encl_curved_loft_shell::shelling_the_curved_loft_refuses_at_a_walls_fit_a_rim_or_its_volume`
at the default ε, `opt-level = 1` (the CI test profile's), the twisted
loft's moved top rims on their offset-fit walls (a 62 × 35 grid):

- each rim's image: 38–39 s, of which 35–36 s is `crossings` (47
  crossings found over 67 knot lines; image degree 5, 241 control
  points);
- the same rim is imaged afresh at each certify, eight times in the
  run, which took 386 s in all (the degree-1 image refused in well
  under a second a call).

## Cause

`edge_nurbs::crossings` places each crossing by `CROSSING_HALVINGS`
(60) halvings, each a full `NurbsSurface::project`. `project` starts
with `project_seed`, a sweep of every span of the wall at
`PROJECT_SEEDS_PER_SPAN²` points, so on a dense fitted wall each
halving costs the whole wall's sweep: 47 × 60 ≈ 2,800 sweeps a rim.
The curved-partner lane and the pcurve mint pay the same.

## What would fix it

Seeding each halving's projection from the bracket's own foot
(`project_from_seed`), with the full projection only where that does
not converge, or caching the image per (carrier, wall, band) across a
run's certifies. Either moves the image's bits only where a seeded
foot converges elsewhere, which the mint and the edge certificate see
alike since they share the function. Not done in the plane-lane switch,
which kept to its one site.

A second witness, local unoptimized runs on the same branch:
`encl_curved_loft_shell::a_moved_curved_fitted_cap_builds_where_its_fit_certifies`
(a fitted cap on a 45 × 45 grid, its side planes' rims now certified at
1e-9 where the degree-1 image refused them) takes 1596 s at 1e-9, against
48 s at 1e-6, where the climb stops at a coarser rung.
