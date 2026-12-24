---
id: a-spline-edge-in-a-plane-parallel-to-its-face-is-stalled-over-a-wide-box
kind: issue
title: A spline edge that lies in its plane over a wide box is stalled where the identity is not proved exactly
status: open
priority: P2
cost: M
opened: 2026-12-24
---

Found by the review of PR 10688. A cubic spline at height `z(x)`, read against a plane at height `h(x)` by `crate::within_band::read`, `Sym<Interval>`, `x` over ±1e-3, default ε:

| `z` | `h` | before PR 10688 | since |
|---|---|---|---|
| `x + 0.4` | `x + 0.4` | within | within, proven |
| `x + 0.4` | `x + 0.1 + 0.3` | within | `Stalled` |
| `1 + 0.1x + 0.2x` | `1 + 0.3x` | within | `Stalled` |
| `x + ε/2` | `x` | within | `Stalled` |

**Why.** The three answers were right for a reason that was not. Limb 2's margin is a bound on the distance beside the signed residual (`Decide::free_identity`). The read door met the two, though they are readings of different reals, and the residual's normal form is tiny once `x` cancels. PR 10688 stopped that, as the same meeting read a line up to 1e-4 below its plane as within it. What is left is the bound, which is as wide as the box, and the proof, which needs the residual to be exactly zero; the literals' roundings are not.

A line is not affected: stage 1 reads its height at its two ends as values of their own (`line_ends_lie`, `crates/geom-brep/src/within_band.rs`).

**Two ways to read it soundly.**

- Stage 1 reads a spline against a plane at its control points, as it reads a line at its ends. Each height is a value of its own, and the net's hull bounds the curve's.
- Limb 2 hands the plane residual's own magnitude over as the enclosure, a number that is its node's.

No body in the suites reaches it: the sweep suite and the editor-core files that build over a box or drive an analysis, its loft files among them, pass alike at PR 10688.
