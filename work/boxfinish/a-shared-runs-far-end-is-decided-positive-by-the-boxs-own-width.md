---
id: a-shared-runs-far-end-is-decided-positive-by-the-boxs-own-width
kind: issue
title: How far two faces both run beside a tangent line is decided by the box's own width, so a leaf parts or refuses with nothing open
status: open
opened: 2026-12-27
priority: P1
cost: M
---

`geom_brep::shared_run`'s `run_on` reads how far two faces both run beside their tangent line at the two ends of an
enclosure, `near` and `far`, each decided as a margin (`SharedRunRead::Run`). **By reading:** `far` is an outer bound.
Over a box it is as wide as the box makes the faces' extents, so it is decided `Positive` where every member's run is
zero. A decided reading leaves nothing open. The pair is then `SharedRun::Straddles`, which the tangency's reader
takes as an answer.

Six scenes of the draw of `the-glue-door-glues-two-tangent-carriers-faces-that-stand-apart` (seeds of
`crates/sweep/probes/touching.rs` at 10024a4c109, ε 1e-9), each with a height boxed. The `f64` record has `Run` `Zero`
twice for a pair where the box's has `Zero`, `Positive`:

| seeds | the box | half-width |
|---|---|---|
| 2843, 4165, 5583 | builds the same body, 4, 4 and 16 `Run` readings turned, nothing open | 2.9e-6, 5.2e-7, 2.1e-6 |
| 1860, 4280, 6605 | **refuses `TangencyUnsupported`, nothing open**, where the nominal builds | 3.1e-6, 1.3e-7, 2.2e-6 |

The drive refuses the first three as parted, and the last three with no reason that a split could act on. All six
stand on `d8e1e723e35` too, which holds PRs 11784, 11811, 11821 and 11827.

**One of them by its numbers** (1860): a rod of radius 0.5 about (1, 1.5) from z = 0.5, its height 1 boxed, less a
block over [0, 1] x [1, 1.5], from z = 0 to 2.

**Closes when** the six certify or leave an opening that a split acts on, with a row for each of the two outcomes.
