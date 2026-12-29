---
id: a-face-of-iso-rows-across-its-walls-seam-measures-the-nets-extension
kind: issue
title: A face whose iso-row loop crosses its closed spline wall's seam finished with a wrong volume and a wrong mesh
status: closed
opened: 2026-12-23
priority: P1
branch: sectarms/image-crosses-the-seam
pr: 10162
closed: 2026-12-24
---


Found by the review of PR 10162, which asked for the body, and measured
on main at `70f4e36bee`.

## What

A closed spline wall, cut by generators into two faces, one of them across
the chart's seam, its rims split at vertices on the seam. Every image is an
iso line inside the knot rectangle, so nothing there runs past the seam.
The loop's lift moves the rows past the seam a period on, and
`topo::props::quad_lane::trim_rectangle` took the lifted loop for a
rectangle of the net: the rectangle lane read the boundary cells'
polynomial extension past the domain, and charged nothing for it.

The body is the barrel of
`crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs`
(`topo::test_support::barrel_solid_split_on_the_seam`), of volume 3.8083719. It validated and finished:

| Cut at | Volume off by | Half-width stated |
| --- | --- | --- |
| 0.0625, 0.875 | 2.49e-2 | 1.7e-14 |
| 0.3, 0.95 | 1.07e-2 | 1.5e-14 |
| 0.05, 0.95 | 1.75e-3 | 1.7e-14 |
| 0.4, 0.999 | 5.7e-6 | 1.6e-14 |
| 0.2, 0.7; 0.25, 0.5; 0.001, 0.4 | refused | |

The mesher read the extension too, with no error and a mesh that
`check_mesh` passes: cut at 0.0625 and 0.875 its volume was off by 1.6e-2,
2.0e-2 and 2.2e-2 at δ 2e-2, 5e-3 and 1e-3.

**Reach.** By hand only, as far as was tried. No verb makes a closed
spline wall. The body's own STEP export refuses at import, and so did all
sixteen STEP files written by hand of a wedge cut from such a wall, three of
them controls whose wall face stands clear of the seam.

## Done when

The loop is not read by the rectangle lane, and the body refuses its
volume by name. PR 10162 does this. The mesher takes a finished body only,
so it is not reached.

PR 10211 gives the body its volume and its mesh back, since both lanes read
the net repeated past its seam: all seven cuts of the table measure the
closed form.
