---
id: a-spline-with-weights-ten-times-apart-has-a-useless-volume-change
kind: issue
title: A spline face with weights ten times apart has a useless bound on its volume's change
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`geom_brep::boundary_move` bounds what a move of a spline face's points
changes the volume by, part by part. A part is charged by its area where
its normals stand near one axis, and by a ball round it where they do
not. It reads at most `MOST_PARTS` (2048) parts past the span cells
(`crates/geom-brep/src/boundary_move.rs`, `parts_excess`), and charges
what is left as it stands.

A chart whose neighbouring weights are far apart runs out of parts with
some still in balls, and a ball's volume does not shrink with ε. On a
4 × 4 biquadratic patch a metre across, at ε = 1e-9:

| weights | parts read | past ε·A |
|---|---|---|
| 1 to 100, graded across the net | 122 | 15% |
| one of 5 among ones | 654 | 13% |
| one of 10 among ones | 1500 | 14% |
| one of 20 among ones | 2052 | 4e7 times |
| 1, 5, 2.2 in turn | 918 | 14% |
| 1, 10, 3.2 in turn | 2052 | 3e7 times |
| 1, 100, 10 in turn | 2052 | 1.5e11 times |

The bound still holds, so no claim is answered wrongly. But a claim on
such a body is `Undetermined` unless its bound is out by that much, and
the tolerance it is told is as large. The quotient bound of a cell
(`crates/geom-brep/src/patch_bound.rs`, `cell_first_quotients`) takes the
weights' whole range over the cell, which is what makes the parts slow to
settle. Taking each part's own control net by subdivision would keep the
weights and the points together.

No body in the repo's tests or fixtures is known to have such weights;
nobody has looked for one.
