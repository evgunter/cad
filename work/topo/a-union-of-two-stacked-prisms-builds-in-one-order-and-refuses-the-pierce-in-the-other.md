---
id: a-union-of-two-stacked-prisms-builds-in-one-order-and-refuses-the-pierce-in-the-other
kind: issue
title: a union of two prisms touching along a shallow edge builds in one operand order and refuses CurvedPierceUnsupported in the other
status: dispatched
opened: 2026-12-24
branch: topo/stacked-prisms-order
---

Seen beside the measurement of
`a-booleans-own-overlap-check-misses-a-run-that-pass-5-reports`, at `f64`
and ε = 1e-9, on `30268a687b8`.

**The two solids.** `a` is the block `[-1, 1] × [-1, 0] × [0, 1]`. `b` is a
prism over a square of side 0.5, on `z ∈ [1, 2]`, so it stands on the plane
of the block's top. Its near side starts `0.3 ε / φ` short of the block's
corner `(1, 0)`, leaves the line `y = 0` at `φ = 3e-8` radians, and crosses
it at a twentieth of the overlap. The rest of `b` lies outside the block.

**What happens.** `union(b, a)` builds two solids that touch along the
overlap, and validates clean. `union(a, b)`, `intersect(a, b)` and
`subtract(a, b)` refuse `CurvedPierceUnsupported` on operand A, though every
face is a plane. Over a sweep of such pairs (`φ` from 3e-8 to 1e-2, both
sides of the line, five height ranges) each op refuses so in 1,296 of its
5,600 runs.

**Not looked at**: which arm refuses (the refusal's `trim` was not read), and
whether the order that builds or the one that refuses is right to.
