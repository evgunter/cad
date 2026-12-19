---
id: a-box-holding-a-one-face-torus-tangent-along-a-parallel-loses-its-cusp-edges-in-the-difference
kind: issue
title: A box holding a one-face torus tangent along a parallel: box ∖ torus fails its result gate with CuspEdgesMissing, at every ε; the other five ops build
status: open
opened: 2026-12-17
priority: P2
cost: M
refs: [c5-plane-torus-cone-cylinder-arms]
---


Filed by SECTTORUS's c5 survey (2026-12-17, main `8bb750d9d5`).

## Measured

A one-face torus: `sweep::revolve` of a single full-circle arc of radius 0.5 centred at `(2, 0)`, its vertex at `(2.5, 0)`, about the `y` axis, `Revolution::Full`. A box `x, z ∈ [−6, 6]`, `y ∈ [−6, 0.5]` holds it, tangent along its top parallel `y = 0.5`. Box ∖ torus fails its result gate at ε 1e-6, 1e-9 and 1e-12:

`ResultInvalid { NotFinished(CuspEdgesMissing { 5v1, 7v1, witness (−2, 0.5, 0) }) }`

The other five runs are right: ∪ the box (volume 936), ∩ the torus (π²), torus ∖ box empty. The answer is the box less the torus, its top face touching the cavity along the circle.
