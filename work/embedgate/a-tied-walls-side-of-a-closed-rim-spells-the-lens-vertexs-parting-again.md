---
id: a-tied-walls-side-of-a-closed-rim-spells-the-lens-vertexs-parting-again
kind: issue
title: leaves_rim reads which side a tied wall parts to by its own expression, beside LensVertex::parting
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

`LensVertex::parting` (`crates/topo/src/injective.rs`) is the direction a
tie puts its second edge, turned to that edge's side, and `parts_toward` is
the reading of it across a line. The lens's, the horn's and the run's readers
ask those two. `leaves_rim`, which came from main, spells both itself:

`at_v.tie.parting_dir.dot(across) * at(at_v.past * sigma)`, then its sign as
`InjectiveRead::DepartureSide`.

The two say one thing today. A change to how a kept tie's side is read would
have to be made in both.

## What is owed

`leaves_rim` asks `parts_toward(at_v.parting(), across * at(sigma))`, if the
two read the same sign the same way, or says why not.
