---
id: a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound
kind: issue
title: a torus face bounded by a spline section's projected image refuses in the chord pass, so a rod or a ball through a donut builds and does not mesh
status: closed
opened: 2026-11-17
priority: P0
cost: M
closed: 2026-12-05
pr: 8033
---


Filed from PR 7052 (SECTARMS, the closed-loop carrier), whose rows meet
it; the torus half of
`cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`,
which names only the sphere. (`trimmed-tessellation-lacks-torus-and-plane-arms`
closed on 2026-11-14 with PR 6950 and does not cover it.)

## Measured

`crates/mesh/tests/quadric_pair_sections.rs`,
`a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`, at δ 5e-3:
the donut `(0.6, 0.2)` about `y` with a rod of radius 0.1 along `z`
through `(0.62, 0.03)` (∪, ∩, donut ∖ rod), and a ball of radius 0.5
against that donut turned 0.7 about `x` and moved `(0.1, 0.35, 0.2)`
(∪, ∩). Every op builds; the section edges are spans of periodic
cubics whose readings hold simple interior knots only. Each then
refuses `UnsupportedCurve` from `mesh::chords::chart_image`
(`crates/mesh/src/chords.rs`): "trimmed analytic face bounded by the
projected image of a spline or line carrier — the trimmed lane bounds
the UV speed of a conic's image only". The refused edge lies between a
torus face and the cylinder or sphere face.

## What a fix owes

A speed bound for a spline's `Pcurve::Projected` image on a torus
chart that the chord pass can read, as the sphere row needs on a sphere
chart (`a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`
measures how loose today's is there).

(LATHE, 2026-11-23, PR for `lathe/mesh-budget-one-band`) The row is renamed
`a_rod_through_a_donut_builds_and_a_ball_against_it_refuses_its_interior_loop`:
with every full revolve one face round its axis, the ball and the donut refuse
upstream of the mesh at every op
(`work/lathe/a-section-loop-inside-two-one-band-curved-faces-refuses-at-the-section-certificate.md`),
so only the donut and the rod still reach the torus face's projected image here.
## Re-banded P0 (2026-11-25)

The teapot's handle union builds, and the joined pot does not mesh: the
section edge between the vessel's sphere and the handle's torus refuses
`UnsupportedCurve` from `mesh::chords::chart_image` ("trimmed analytic
face bounded by the projected image of a spline or line carrier — the
trimmed lane bounds the UV speed of a conic's image only"), measured on
the tour's `tess-budget` sweep at δ 2e-4 (`teapot/teapotvessel`). Teapot
wall 2 (`demos/tour/src/teapot.rs`, `wall_probes`) pins it, so this row
is a stop of the P0 umbrella `splice/curved-demo-joins-build` and
carries its band. The joined pot needs both this row and its sphere half, `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`.

- 2026-12-02 — (TESSLANE) **Dispatched**: the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes` (P0, H, dual review; branch `tesslane/projected-spline-trims`) takes this row's torus half with its sibling's, measured first.

## 2026-12-02 — answered, in review (TESSLANE, branch `tesslane/projected-spline-trims`)

The chord pass admits a spline's projected image (`chords::chart_image`), and its speed bound is read span by span (`geom_brep`'s `speed::net_stretches`). Measured at ε 1e-9, δ 5e-3: the donut × rod torus image bounds `(1.094, 4.374)` where it moves at `(1.090, 4.292)` (the whole-net box read `(1.377, 36.99)`); the ball × donut torus image `(6.375, 12.88)` against `(6.281, 12.59)`, and the teapot's `(1.269, 6.625)` against `(0.162, 6.318)`, where the whole-net box held a point of the core circle and refused. Donut × rod (∪, ∩, ∖), ball × donut (six ops) and the teapot's joined pot mesh closed, wound and within δ at δ 2e-2, 5e-3, 1e-3, 2e-4 (`quadric_pair_sections::a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`, the tour's `teapot::wall_probes`).

## 2026-12-04 — the fix pass of PR 8033: the lever is read off the net restricted to each part

After review the bound's lever is read off the box of the net RESTRICTED to each part of the asked span (cut at the net's knots and the image's own piece breaks, `projected::piece_controls` at `Interval`), in place of a knot span's `p + 1` controls' box; the speed is still each knot span's own. On fitted sections it is never above the window's bound (0.991 to 1.000 of it over 50 section half-edges) and no triangle count moved. The numbers above are the window's; the restricted reading's on the torus images were not tabulated apart from that ratio.
