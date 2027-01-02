---
id: a-driven-pots-shell-spends-a-minute-placing-crossings-in-its-spheres-region
kind: issue
title: One leaf of a driven pot's shell takes one to two minutes, in the placing of a crossing under the sphere's region reading
status: open
opened: 2026-12-28
priority: P2
cost: M
---


The corpus vessel (a disc, a foot, a sphere's zone and a mouth), shelled with a
wall of 1/128 m and driven over one variable at ±1e-7, in one leaf, optimized at
level 1 (2026-12-28):

| what moves | the shell | time |
|---|---|---|
| the base's height | sealed | 57 s |
| the base's height | the mouth open | 17 s |
| the wall | the mouth open | 127 s |
| the wall | sealed | not done in 200 s |

A rod takes 3 to 5 s and a dome 18 s. At ±1e-10 the sealed one takes 61 s, so
the width is not the cause, and the embedding question's pairs are a member's.

Seven of eight stack samples of the first, five seconds apart, are in one place:
`topo::sphere_region` reads a leg (`region::read_leg`, `OnSurface::meet`), and
`geom_brep::curve_face::cross::place_past` places the crossing it meets
(`Span::place_root_by`, `curve_face::carrier_distance::reading`). Not traced: how
many legs are read, whether they are the same few, and what the search over the
span halves for.

On main 6290b964f24 (2027-01-02) `topo::shell` alone of such a pot, its mouth
closed by a disc and its wall 1/256 m, takes 3 to 8 s with its base or its wall
moving by ±1e-7. The drive above is not measured again since.
