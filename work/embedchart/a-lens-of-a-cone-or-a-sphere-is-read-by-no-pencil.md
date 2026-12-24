---
id: a-lens-of-a-cone-or-a-sphere-is-read-by-no-pencil
kind: issue
title: A lens whose faces are not both cylinders (a cone or sphere, mitres and reducers) is read by no pencil, and the second-derivative rule is not built: such a lens refuses SecondOrder at its node
status: open
opened: 2026-12-05
priority: P3
cost: H
---


## Finding

Filed by `embedchart/lens-pencil` (PR 8236) on 2026-12-05, at review (B-S9).

`injective::pencil` reads a lens's node only where both faces' carriers are
cylinders: their quadrics are read off `Implicit::Cylinder`. A cone's carrier
in `Psi` is a distance to one nappe, not a quadric, and needs its quadratic
form restricted to that nappe; a sphere's is a quadric the pencil does not
build. Quadric pairs tangent to one common sphere (mitres, reducers) would read
by the same pencil once their quadrics are built. The second-derivative rule
(the designers' general form, `analysis/design-fork/node-lens` round 2) is not
built either. Every such lens refuses `Uncertified { Vertex(V), SecondOrder }`
at its node, typed. No witness in the corpus asks one: the census's remaining
14 `SecondOrder` asks at a node are all equal-cylinder bodies
(`work/embedchart/exits-behind-the-lens-once-its-pencil-reads-it.md`, closed; what is left
of them is on `a-vertex-alone-pair-both-read-on-through-the-vertex-refuses` and
`the-bare-embedding-question-is-asked-without-the-bodys-point-ties`). Build
it when a witness does.
