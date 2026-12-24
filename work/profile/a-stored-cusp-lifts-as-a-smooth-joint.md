---
id: a-stored-cusp-lifts-as-a-smooth-joint
kind: issue
title: The lift writes a stored cusp as .tangent(), so it does not lift, and onto a circle's arc it lifts as another loop
status: open
opened: 2026-12-24
priority: P2
---

Found by the second review of `ellipse_to` (PR 10480, R4), and older than
that verb. The lift writes every joint of no turn as `.tangent()`, a
reversed one too (`crates/profile/src/lift.rs`).

A wall from (2, 0) to (2, 5), then a cusp, then a leg, closed by two lines:

| the leg after `.cusp()` | what the lift answers |
|---|---|
| `tangent_arc_to((0, 3))` | `Mismatch`: the lifted program draws a different loop |
| `ellipse_to` about (0, 5), 2:1, clockwise to (0, 4) | `ReplayRefused`, on `JunctionCusp` |

The replay's comparison catches both, so no wrong program comes out. A
cusp is to be written `.cusp()`, by the sign of the turn's cosine, which
the joint's reading has.

Witness: the end of `d5s_joints_in_full`,
`crates/profile/tests/review_d5_second.rs` at `c190dabff`.
