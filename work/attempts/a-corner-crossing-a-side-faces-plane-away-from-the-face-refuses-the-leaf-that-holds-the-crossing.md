---
id: a-corner-crossing-a-side-faces-plane-away-from-the-face-refuses-the-leaf-that-holds-the-crossing
kind: issue
title: A corner that crosses the plane of the other body's side face, away from that face, refuses every leaf that holds the crossing
status: open
opened: 2026-12-24
priority: P2
---

Measured behind PR 10725, with that PR's change laid on
`attempts/pair-walk` (PR 10503), at ε 1e-9.

**Pose.** The unit block, and a prism over the triangle
`(2.5,0.5), (2.5,2), (1,2)` slid along `x` by `d`, both over `z` in `[0,1]`.
The two never touch: the block's nearest corner is 0.35 from the triangle's
long side. Their union certifies over each leaf on one side of `d = 0`,
`1e-3 ± 5e-4`, `4e-3 ± 2e-3`, `2e-3 ± 1.9e-3` and `-2e-3 ± 1.9e-3` among
them. A leaf that holds `d = 0` refuses, `1e-3 ± 5e-3` and `0 ± 0.02` alike:

    Escalated { decision: Coincidence(VertexOnFace), margin: [-0.004, 0.006],
                predicate: "topo::ReduceRead::VertexFaceSide" }

(on `main` the predicate is `topo::VertexFaceRead::Plane`, and a square
beside a triangle refuses the same way).

There the triangle's corner `(1+d, 2)` passes the plane `x = 1` of the
block's side, a unit away from that side. The reduction reads which side of
the *plane* the vertex is on before it asks whether the vertex is near the
*face*, so an answer that nothing rests on is undecided. Splitting narrows
the refusal to the leaves at `d = 0` and never clears it.

**Ordinary**, since any two corners that line up along an axis do it. How
often a drive meets it was not measured.

**Done** when `0 ± 0.02` certifies, or its refusal rests on a reading that
the result needs.
