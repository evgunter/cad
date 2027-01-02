---
id: a-documents-path-stays-in-one-plane
kind: issue
title: A document's path stays in one plane, so a tube bent in two planes cannot be written as one sweep
status: parked
opened: 2027-01-02
priority: P2
cost: H
refs: [a-path-sweep-refuses-a-chain-out-of-one-plane, the-outline-a-screw-closes-is-written-as-a-path]
blocked_on: [a-path-sweep-refuses-a-chain-out-of-one-plane, the-outline-a-screw-closes-is-written-as-a-path]
---

`Node::Path` (`crates/editor-core/src/node.rs`) holds a flat chain of steps. A
tube bent in two planes is then a union of sweeps, or a fit. Every wall of it is
exact, and DESIGN `[variables.kinds]` says how it is written: one chain in one
3-D space, in today's steps, where a point may have a third number and a bend
may go toward a direction (`docs/PATHS-DESIGN.md`, "The open end").

It waits on `work/lathe/a-path-sweep-refuses-a-chain-out-of-one-plane.md`, the
kernel's half.

**One table of steps.** `transition_table!` (`crates/profile/src/path/program.rs`)
declares state, verb, kernel function and next state, and none of those names a
dimension; what its rows take does (`Point2`, `dx, dy`, `ArcSide`). So one
table, generic over the space, should serve profiles, outlines and paths. This
was read and not tried. If it can't, what must not be written twice is what a
step means.

## Done when

- A document and Python write the tube of PATHS both ways, by turns and by
  places, and the two sweeps are the same body.
- A flat path is stored and read as it is today, and its `heading` means the same.
- Every step works in space or refuses by name at its step, and a path that sets off
  along z does one or the other at the sweep, whose `heading` places its left.
- A side read from an earlier bend follows that bend when it is edited, and a
  written direction stays.
- A sharp corner whose arc leaves it out of the corner's plane builds.
- The viewer shows such a path and edits its points in space, and its test of
  whether a section reaches inside a corner (`crates/viewer/src/sketch.rs`)
  reads each corner in its own plane.
