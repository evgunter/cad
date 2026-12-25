---
id: a-stop-refused-before-the-crossing-beside-it-is-found-stays-refused
kind: issue
title: The curve-pair walk refuses at a stop that it read before it found the crossing beside it, and does not ask that crossing afterwards
status: open
opened: 2026-12-25
priority: P2
cost: M
---


A meeting found answers for its stretch (`curve_pair::walk`, "A found meeting answers for its stretch"), and it is
asked of each pair of pieces as the walk comes to it. A pair that the walk stops at first, beside a crossing that it
has not found yet, is polished and read there. Where that reading refuses, the refusal is held, and the crossing
found next is not asked about it. So whether the pair answers turns on the order in which the pieces come.

**Measured** 2026-12-25 on PR 11002's branch, ε 1e-9: the line along `x` over `(-0.1, 0.25)` against the straight
quadratic `y = 1e-2·(x − 9e-8)` with controls at `x = -0.2, 0.055, 0.31`. It refuses with `MeetRead::Window`,
`[0, 1.005e-8]`, and names the crossing at its root among what it found. The same carriers over other spans answer.
Main was not asked.

**What would close it**, not built: hold a stop's refusal with its pieces and its record, and ask the meetings found
about it once the walk is done.
