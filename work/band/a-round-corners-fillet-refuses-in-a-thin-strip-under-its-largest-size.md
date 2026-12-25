---
id: a-round-corners-fillet-refuses-in-a-thin-strip-under-its-largest-size
kind: issue
title: blend: at a corner with a round rim a fillet refuses in a thin strip under the size where its bands come apart, where a chamfer builds
status: open
opened: 2026-12-25
priority: P3
cost: M
---


Two rolled bands at a corner come apart at a size known in closed form
(½ on the half disc of radius 1). Just under it the fillet refuses
`UnbuiltEnd::SeamUnread`, and the chamfer, whose bands cross at an angle,
builds. Measured on the half disc, whole top rim, 2026-12-25:

| ε | builds up to | refuses from |
|---|---|---|
| 1e-6 | 0.5 − 3e-4 | 0.5 − 1e-4 |
| 1e-9 | 0.5 − 1e-5 | 0.5 − 3e-6 |
| 2e-12 | 0.5 − 2e-4 | 0.5 − 1e-4 |

**Where it stops.** The seam's fit is not what refuses: its points are
spaced by the branch point of the rims' crossing (`Seam::crowd`), and it
is within its bound. Limb 3 of the certificate refuses, its transversality
straddling zero in a box beside the node
(`crates/geom-brep/src/ssi/certify.rs`). Toward the limit the rims cross
at a sine `s` that goes to zero, so at a distance `d` from the node the
bands' angle is about `s·d`, while a box's own spread is about its width.
A box's pad is a fixed share of `d` (`NODE_PAD_SHARE`,
`NODE_PAD_SHARE_R3`), so for a small enough `s` the spread wins at every
scale. Finer knots toward the node change nothing (tried, down to a share
of 0.03 a knot): the pad is not the link's width.

**What would cure it**: a pad whose share follows the angle that the node's
own reading finds between its two arcs, or a one-point reading of the two
gradients for a torus, which drops the spread's first order.
