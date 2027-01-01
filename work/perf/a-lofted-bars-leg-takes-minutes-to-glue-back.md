---
id: a-lofted-bars-leg-takes-minutes-to-glue-back
kind: issue
title: A leg cut off a lofted bar takes 155 s to glue back at opt 3, in the section reading of neighbouring spline walls
status: open
priority: P2
opened: 2026-12-29
---

A plate 0.1 thick and 1 wide is lofted up, over and down again: seven sections at
degree 2, six faces, all but the two ends splines. A brick cuts 0.7 off one leg.
Release build, tolerance 1e-9, a 4-core cloud box with two other processes on it,
main at `cd1be3b16e`:

| operation | time |
|---|---|
| the plate less the brick, or their common part | 4 s |
| the two parts united | 156 s |
| one part less the other | 168 s |

With five sections in place of seven the union takes 46 s. A bar swept along a spline
in 17 stations took 498 s to unite, and then refused (`JoinedRestUnread`). A body of
the same size with one spline wall and seven flat faces takes 0.7 s.

Eight stacks taken a few seconds apart, in the difference, were all in
`boolean::ops::no_crossings_pass`, under `section_cert::spline_pair` and
`geom_brep::pair_section::spline_pair::section_read`, most of them in
`ssi::four::walk_faces`. By reading and not measured: the pairs are a wall of one part
and a neighbouring wall of the other, which meet only along the edge that the two
parts share.
