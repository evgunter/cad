---
id: a-pocket-filled-again-on-a-cone-refuses
kind: issue
title: A pocket cut in a cone's side and filled again refuses: the join asks an arc of a hyperbola which family of the cone's lines it follows
status: closed
opened: 2026-12-29
closed: 2026-12-30
priority: P0
cost: M
refs: [a-split-spline-seam-on-one-wall-never-joins-or-finishes, a-pocket-filled-again-on-a-whole-turn-wall-keeps-its-rim]
---


## What

A cone's frustum (radii 1.3 at height 0 and 0.9 at height 2, turned in one
piece) less a block that reaches into its side, and then united with the piece
that was cut out. Both cuts build. The union refuses, in either order, at ε
1e-9, on main at 9eef79b9612's merge as on #11417's branch:

| block, across the axis and along it | rest | piece |
|---|---|---|
| `x < −0.5`, `−0.3 < z < 0.25`, height 0.6 to 1.4 | 7.42765888 | 0.25877114 |
| `x > 0.5`, `0.1 < z < 0.5`, the same heights | 7.51000109 | 0.17642893 |
| `−0.25 < x < 0.3`, `z > 0.5`, the same heights | 7.42765888 | 0.25877114 |

The frustum's volume is 7.68643003, which each pair adds up to. The refusal is
`JoinUndecided`, `ChartClass(Image(ImageMismatch { image: Harmonic }))`, "a
spline carrier has no {1, cos, sin, t} form; its image is the projected one",
at a corner of the pocket's rim.

## Cause

The rim's four edges lie on the cone. Two are cut by planes across the axis and
are circles. Two are cut by planes along the axis, and are arcs of hyperbolas:
no carrier kind holds a hyperbola (`geom::Curve3`), so they are splines, and
rightly.

Once the piece is back, both sides of the rim are one cone, so
`edge_join::joinable` asks at each corner whether the two edges there are one
curve on it. It names each by the iso family of the chart that it follows
(`geom_brep::chart_iso_family`), and that reading has no arm for a spline
carrier: `derive_class_zero` refuses it before anything of the arc is read. The
arc's image is there and is certified, and nothing is wrong with it. So the
question is not answered *no family*, as it is for a cone's tilted section. It
is refused.

## Relation

- `work/pcert/a-split-spline-seam-on-one-wall-never-joins-or-finishes.md` is the
  same reading at a vertex that splits one spline, which should join. This row is
  a corner, which should stay.
- With this cured the rim still stays on a wall of a whole turn:
  `a-pocket-filled-again-on-a-whole-turn-wall-keeps-its-rim`.

## Done when

The three unions build, both ways round, with the frustum's volume, at ε 1e-6,
1e-9 and 1.37e-12.

## Closed

`edge_join::spline_corner` reads the two edges by their carriers and not by an
iso family: two whose directions at the vertex are definitely not opposite are a
corner. The three unions build in both orders at the frustum's volume, and so
does a leaning block's, whose rim is two ellipses and two hyperbolas:
`crates/sweep/tests/a_pocket_in_a_cone_is_filled_again.rs`. The rim stays, as on
every wall of a whole turn.
