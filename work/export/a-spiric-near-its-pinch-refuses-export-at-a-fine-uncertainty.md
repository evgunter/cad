---
id: a-spiric-near-its-pinch-refuses-export-at-a-fine-uncertainty
kind: issue
title: A long arc of a spiric whose plane nears R - r takes more than 1024 evenly spaced intervals, so its STEP export refuses at a fine uncertainty
status: open
opened: 2026-12-26
priority: P4
cost: M
---


Found by `export/spiric-fourth-order`.

The writer's spline (`crates/step-export/src/spiric.rs`) interpolates a
spiric at evenly spaced `v`, at most 1024 intervals. As the plane's
distance `|d|` nears `R − r`, the oval's derivatives peak about `v = π`,
and the spacing that the peak asks for is spent on the whole arc.

Measured on `R = 0.09375`, `r = 0.0703125`, over a whole turn (the
certified bound must be a quarter of the uncertainty):

| `\|d\|/(R − r)` | certifies at | refuses at |
|---|---|---|
| 0.9 | 1.37e-12, 1024 intervals | 1e-14 |
| 0.99 | 1e-9, 512 | 1.37e-12 |
| 0.999 | 1e-6, 512 | 1e-9 |
| 0.9999 | 1e-4, 1024 | 1e-6 |

An arc clear of the pinch is untouched: over `v ∈ [−0.89, 0.89]` each of
these takes 128 intervals at 1.37e-12. The refusal is typed and true
(`UnsupportedCurve`, "spiric: export tolerance not met").

No body of ours is known to meet it, since a whole turn is not what a cut
leaves. The Boolean splits the ovals of a full torus cut in two at
`v = ±π/2`, so its edges span half a turn, and a torus cut at
`|d| = 0.987·(R − r)` exported at 1.37e-12 (PR 11425's review).

**What would close it.** Nodes graded towards the peak. The certificate
(`certified_error`) already holds on any cells; the interpolation on uneven
parameters puts its knots off the nodes, which the bound allows for by
cutting its cells there.
