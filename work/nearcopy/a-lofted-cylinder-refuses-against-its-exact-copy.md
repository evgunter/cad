---
id: a-lofted-cylinder-refuses-against-its-exact-copy
kind: issue
title: A lofted cylinder refuses every operation against its exact copy
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [a-pair-of-spline-faces-that-only-touch-is-taken-for-one-that-covers, coincident-spline-copies-on-two-nets-walk-to-the-piece-budget]
---

A solid united with itself is that solid, and a loft with round sections is refused there.

**Measured** (default ε): `sweep::test_support::lofted_cylinder(1.0)` against a copy of it, not moved and moved by up to
3 ε along `x`, `y`, `z` and a diagonal. Union, intersection and both differences refuse `ShellWitnessExhausted` in each
of the poses drawn, the one not moved among them, and did before PR 11872 too. A copy turned by a hair about its axis
refuses `Escalated`. A ball, a rod, a frustum, a cone, a dome, a lantern and a torus build in those poses.

Which reading leaves the shell with no side and no partner has not been looked at.

**Done when** the four operations of the lofted cylinder and its exact copy give the cylinder, the cylinder, nothing and
nothing, with a row for each, and the moved copies build right or refuse in band.
