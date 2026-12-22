---
id: a-torus-face-sums-its-flux-about-the-torus-centre
kind: issue
title: A torus face's closed form levers its flux from the torus centre, so a face far from it reads its rounding at that distance
status: open
opened: 2026-12-17
priority: P1
cost: M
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
