---
id: a-spline-wall-crossing-a-cone-at-its-apex-lists-no-node
kind: issue
title: A spline wall through a cone's apex along two rulings refuses, since its node at the apex is not listed and no arc is carried to it
status: open
opened: 2026-12-22
priority: P2
cost: H
---

## What happens

A spline wall through a cone's apex that holds two directions of the
cone (the wall through the axis is the plain case) meets it in two
curves crossing at the apex. `φ = f∘S` has a nondegenerate critical
point there, a node by its Hessian, as `crates/geom-brep/README.md` C5
says ("at a cone's apex `f`'s own quadratic form on `T`"). The sweep
isolates it and then declines, and the whole reading refuses
`Escalated { predicate: "ssi_tube_transversality_straddle" }`. The answer
is sound and typed, and it is slow: 7 to 43 s for the two poses of
`cone_rows::a_wall_through_the_apex_along_two_rulings_refuses`
(`crates/geom-brep/src/pair_section/spline_implicit/curved/cone_rows.rs`).

A wall that touches the cone at the apex alone is one touch and is
listed, and a wall `10⁻⁴` m off the apex lists its small loop.

## Why

The node reading assumes a smooth point of the partner:

- `node_frame` (`pair_section/spline_implicit/sweep/critical.rs`) reads
  the wall's side of the partner from the sign of `∇f·n`, which is zero
  at the apex, so the point is left `Open` and the sweep declines.
- The march crosses the apex without a node to stop at, and limb 3's
  tube there encloses `∇φ = 0`.
- `settle_reach` (`ssi/node.rs`) takes the Hessian to metres by `∇f`'s
  length over the node's box. At the apex that length is about the box's
  own width, so the reach collapses and no end span is admitted.

## What would close it

- A side label that the apex can carry. `SectionNode::above` is the
  residual's sign there, not a side of a tangent plane.
- A settle reach read from the cone's own scale at the apex, where a
  distance `d` along the wall is a residual of order `d` in metres and
  not `d²`.
- A reading of what `topo` does with such a node beside a spline face
  (`boolean/node.rs`, `apex_node`), which nothing reaches today.
