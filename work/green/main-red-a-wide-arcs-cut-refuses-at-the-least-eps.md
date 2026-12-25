---
id: main-red-a-wide-arcs-cut-refuses-at-the-least-eps
kind: issue
title: Main red at the least eps: a_wide_arc_is_cut_where_the_fraction_says, five of its twelve cuts refuse at the loft's finish
status: open
opened: 2026-12-25
priority: P1
cost: M
---


Found by LOFTMATCH (PR 10577), running the match's rows at the least eps.

## The finding

`sweep::all a_lofts_match_decides_its_walls::a_wide_arc_is_cut_where_the_fraction_says`
(PR 10667) fails at the least eps (1.37e-12) on plain main at
`ec1128c116` (run 51709730611), and passes at the default eps and at 1e-6
on PR 10577's branch, which holds that main. The other ten rows of the
suite pass at the least eps.

The loft is a keyhole's 270 degree arc and its chord to the same, smaller,
cut by a strut part way along the arc. Five of the twelve cuts build
walls and then refuse at the body's finish:

| fraction | what it says |
| --- | --- |
| 1e-7 | the faces turn tangent between samples 2 and 3, too near to classify |
| 1e-5, 1 - 1e-5 | the angle between two faces at an edge is undecided (a sliver) |
| 1e-3, 0.999 | whether two smooth faces curve apart at an edge is undecided |

The cause is not traced. All five are near an end of the arc, and a cut
there leaves a wall much narrower than its neighbour, where rounding in
the walls' shared seam could pass an eps this small.

## What would settle it

Either the walls' shared seam read as smooth by construction, as a cut of
one arc is, or the row holding at this eps the cuts that the kernel can
decide there.
