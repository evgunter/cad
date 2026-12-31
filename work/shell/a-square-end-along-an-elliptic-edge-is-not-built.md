---
id: a-square-end-along-an-elliptic-edge-is-not-built
kind: issue
title: A shell with square ends refuses at a round tube cut on a slant, whose edge is an ellipse
status: open
opened: 2026-12-29
priority: P1
---


## What

A square end stands in from its edge along the kept face's own normals. Along
an ellipse, the edge of a round wall cut on a slant, those normals sweep a
surface that is no plane, cylinder or cone, and the kernel has no kind for it.
`shell_open` refuses `NoSquareEnd`, with `SquareEndBar::Edge`
(`crates/topo/src/shell/square.rs`), wherever the mouth narrows at such an
edge. It does so for part of every slanted mouth: on one side of the ellipse
the wall leans over the opening, and on the other away from it.

The part: a round bar of radius 1, cut 0.3 rad off square, opened at the cut
with a wall of 0.2. Flat ends open it.
`a_tube_cut_on_a_slant_has_no_square_end`
(`crates/sweep/tests/shell_square_ends.rs`) pins both. A tube mitred to meet
another is this part, so it is an ordinary one.

## Owed

The end's surface. It is ruled: along the edge `c(u)`, `c(u) - v n(u)` for `v`
from 0 to `t`, with `n` the wall's normal, so on a round wall it runs from the
edge to the ellipse of radius `R - t` in the same plane of rulings. It has an
exact rational form, of degree two along the edge and one across. What is
owed beside it is where it takes over from the flat end, at the two points of
the ellipse where the wall stands square to the cut: the end is flat on one
side and this surface on the other, and the two are tangent there.
