---
id: conic-doors-walk-their-taylor-terms-through-the-harmonics-noise
kind: issue
title: The ellipse x torus and conic x quadric doors walk their Taylor terms through the harmonics' noise, which grows like the carrier's size to the residual's degree
status: closed
opened: 2026-10-14
closed: 2026-12-24
priority: P3
cost: M
refs: [circle-torus-roots-refuse-large-circles-for-want-of-recentering]
---


Found by the sweep of the circle × torus recentering fix (branch
`germ/circle-torus-recentering`). That fix gave
`geom_brep::half_angle::certified_subdivision` a jet
(`SubdivisionFrame::jet`): `F` and its first three derivatives read at
the carrier point, each charged its own rounding, so the harmonics'
noise enters only the global `|F⁗|` bound. Only the circle × torus door
hands it one. Every `SubdivisionFrame` is constructed with a `jet:`
field, so this list is complete:

| site | noise it walks through | disposition |
|---|---|---|
| `geom_brep::curve_face::circle_torus::circle_torus_roots` | the torus form's coefficients' charge (`geom_brep::ConicTorusForm`), `~ρ⁴` | fixed (`geom_brep::conic_torus_jet`) |
| `geom_brep::curve_face::ellipse_torus::torus_walk` | the torus form's coefficients' charge (`geom_brep::ConicTorusForm`), `~ρ⁴` | fixed (`geom_brep::conic_torus_jet`, PR 9167; its rows `ellipse_torus::torus_rows::a_large_ellipse_beside_its_stored_point_is_answered_truly`) |
| `geom_brep::curve_face::conic_quadric::ladder_frame` (a conic tilted to a wall, an ellipse against a sphere) | the form's noise (`geom::ConicPoly::noise`), `~ρ²` | **open**: the ρ = 1500 circle tilted to a unit wall of `circle-torus-meters-accept-an-unreadable-reading` is this pose; a quadric jet (`S`, `S′`, … of `|⊥q|²`) would read it at the point. Unmeasured how many refusals it would turn |
| `topo::boolean::section_cert::ruling` (`roots`) | `rounding_charge(t1² + 4·t2·t0)` | not measured: a ruling's quadratic, whose terms are the chart's own; no evidence of a far-centred expansion |
| `geom_brep::curve_pair::pose::coplanar_ellipse_circle` | the pair's harmonics | not measured, as above |
| `geom_brep::curve_pair::pose::coplanar_ellipses` | `rounding_charge(terms)` of the level polynomial | not measured, as above |

What the pattern cannot see: harmonic readings outside the walk — the
first-harmonic door (`geom_brep::curve_face::circle_roots::first_harmonic_roots`,
which charges its extremes' own bounds) and the ladders' quartics
(escalations only) — are not walks and carry no `jet`.

The circle × torus measurement (mpmath oracle on exact binary inputs,
grazing/crossing/clear poses, ρ from 1 to 1000 m, ε = 1e-6, 1e-9 and
1e-12) is in that branch's PR body; it is the shape a sweep of these
doors would take.

Moved from GERMCERT to GERM on 2026-11-02, by `git mv`, when GERMCERT merged into GERM: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so GERM, GERMCERT, ROOTS and APEX came in under one budget.

- 2026-11-24 (sectcone, PR 7637): the table's `topo::boolean::section_cert::ruling` (`roots`) row is retired with that module; the cone pairs read on the section value, whose rounding charges are scheduled by `work/oneround/site-rounding-charges-owed-a-re-posing.md`.

## Closed (2026-12-24, tracker clean-up): fixed

No walk in the table reads its terms through the harmonics' noise any more. The torus was fixed by PR 9167, and the wall and sphere walks step a distance on their own local terms (`conic_distance::walk`, `Terms::Local`, PR 9591). The coplanar pair (`curve_pair::pose::coplanar_ellipses`) hands `subdivided` a `Terms::Local` too, and `section_cert::ruling` is retired. `HalfAngleFrame { jet: None }` is built only by the cone's ladder in `conic_quadric.rs`, whose re-posing is held by `work/oneround/site-rounding-charges-owed-a-re-posing.md`.
