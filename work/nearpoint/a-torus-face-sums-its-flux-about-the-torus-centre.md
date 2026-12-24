---
id: a-torus-face-sums-its-flux-about-the-torus-centre
kind: issue
title: A torus face's closed form levers its flux from the torus centre, so a face far from it reads its rounding at that distance
status: closed
opened: 2026-12-17
priority: P1
cost: M
closed: 2026-12-24
---


Filed by the far-point design fork (`[ev]` PR 9501, which Ev approved
on 2026-12-17); both designers found it, and it had no row.

## What

`geom_brep::props::curved::torus_face` (`crates/geom-brep/src/props/curved.rs:6594`)
sums each loop's vector area about the torus centre
(`loop_vector_area(edges, center)`, line 6610) and takes the flux as
`chart.flux + center·A⃗`. It is the cylinder's, cone's and sphere's
defect: on a face far from the centre the terms are the centre's
distance squared and cancel to the face's own flux, so the rounding of
`p − center` at the centre's magnitude reaches the flux times that
distance again. A torus's centre is intrinsic, which PR 6505's clause
kept as a lever; `[geom-brep.face-anchored]` as ratified by PR 9501
no longer does.

## Cure

Read the face as `.shape` says: position term `(a − c)·A⃗` about the
anchor over loops closed by
`a-face-is-read-closed-through-its-carriers-and-stored-vertex-points`,
plus the shape term, the anchor's error-free offset from the torus
times the projected area and a curvature term read at the face. The
designers' integrand about a surface point `q`: `(x − q)·n =
r(1 − m_q·m) + (k(u) − k(u_q))·m`, elementary. Measure first: a ring
torus face of a 700 m / 50 m torus (the `sweep session_box_reach`
family) turned and moved, against an mpmath reference, before and
after. Covers f64 and `T: Decide`, and `topo`'s `props::closed_form_of`.

## Closed (NEARPOINT, 2026-12-24)

PR 10189 merged (`39826b2923`). A torus face now reads no datum at a lever: each loop is read about a point of the torus beside one of its own stored points. A metre patch of a 700 m / 50 m torus missed its shape term by up to 5.7e-11 of its area; it now lands within 1.3e-13. Patches of a 200 km torus went from 3.9e-6 to 1.7e-11, and a micrometre ribbon from 4.6e-5 to 3.1e-12. A body with one such wall went from 1.6e-11 to 8.2e-14 of its volume, with a pad of 0.

It went through a paired review (no MAJOR), a fix pass, and a confirming read (CONFIRMED-WITH-NITS). That read used its own 60-digit double integral, and it checked mutants of the stand-off term, of topo's routing and of the rim arms. All of them now go red.

The choice of each loop's point stands for loops on their torus. Off the torus, within the band, it moves the value by band × face size. That is the same open question as `a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings`.
