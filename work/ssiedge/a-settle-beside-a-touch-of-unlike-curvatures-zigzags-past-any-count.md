---
id: a-settle-beside-a-touch-of-unlike-curvatures-zigzags-past-any-count
kind: issue
title: A march's settle beside a touch whose two curvatures differ zigzags, and no count of corrections covers it
status: open
opened: 2026-12-26
priority: P3
cost: H
---

The march's settle (`crates/geom-brep/src/ssi/march.rs`, `settle_with`) is
minimum-norm Newton with a count of corrections, `SSI_NEWTON_ITERS`. Beside a
touch the residual is quadratic across the locus, `f = (k·y² + z²)/2`, `k` the
ratio of the two relative curvatures in the state's own units (a chart's
parameters stretch it). Where `k` is one, each correction
quarters the residual. Where it is not, the corrections zigzag across the
flatter direction, and the residual falls by less at each.

Measured on that model, 3,000 random starts for each `k`:

| k | worst mean factor for each correction | most corrections for a fall of 1e-12 |
|---|---|---|
| 1 | 0.25 | 20 |
| 2 | 0.25 | 21 |
| 5 | 0.44 | 35 |
| 10 | not kept | 54 |
| 20 | 0.69 | 75 |
| 100 | 0.90 | 267 |
| 1000 | 0.97 | 945 |

Seen in the kernel, its `k` not measured: a rod 30 ε into a lofted barrel's bulge at ε
1e-9 takes 23 corrections to reach a hundredth of ε, its residual falling by
about 0.35 over each two.

So no fixed count covers every converging settle, and one that spends the
count is handed back mid-way, kept where its residual is within ε. Its place
along the surfaces can then be many ε off the locus. At a count of 8 that made
a loop's first point 59 ε off its vertex at ε 1e-6. No shape is known to spend
the count of 64.

A settle that did not zigzag would need the residual's second derivatives, or
a start stepped along the flatter direction.

**Done when** the count covers every converging settle by its construction, or
a settle that spends it is told from one that has stopped, by whoever keeps it.
