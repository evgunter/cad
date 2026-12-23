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
isolates it, and decides its distance from the apex against the band
(`ImplicitForm::off_apex`, `crates/geom-brep/src/ssi/residual.rs`): within
it the pair refuses `Pinched { predicate: "spline_node_at_apex" }`, in
band it escalates
(`cone_rows::a_node_within_the_band_of_the_apex_refuses`,
`cone_rows::a_wall_through_the_apex_along_two_rulings_refuses`,
`crates/geom-brep/src/pair_section/spline_implicit/curved/cone_rows.rs`).

A wall just past the band of the apex can also refuse, `Escalated`, and
slowly, since the whole reading is asked. The section alone, on one
container at opt-level 1, for the bowed wall beside the axis at half-angles 0.15,
0.5 and 1.3 and 12 to 1000 `ε` from the apex: 2 to 3 s at `ε = 1e-6`, 7
to 9 s at 1e-9, 29 to 38 s at 1e-12; the other poses there answer in under
0.3 s, but for one at 1e-6 that lists its section in 2.7 s. The review of
PR 9817 saw refusals there of 42 to 240 s at opt-level 1.

A wall that touches the cone at the apex alone is one touch and is
listed, and a wall `10⁻⁴` m off the apex lists its small loop.

## Why

The node reading assumes a smooth point of the partner:

- `node_frame` (`pair_section/spline_implicit/sweep/critical.rs`) reads
  the wall's side of the partner from the sign of `∇f·n`, which has no
  meaning at the apex, so the sweep declines there before reading it.
- Were it asked, the march would cross the apex without a node to stop at, and limb 3's
  tube there would enclose `∇φ = 0`.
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

A prototype that lists the node with its four arcs is on the branch
`sectarms/nurbs-cone-arm-2` (no PR): the two walls through the apex list
at `ε` 1e-6, 1e-9 and 1e-12. It has no boolean run, no mutant and no fuzz,
and its merge with the refusal above is not done.
