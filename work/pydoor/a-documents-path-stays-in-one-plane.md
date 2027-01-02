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

`Node::Path` (`crates/editor-core/src/node.rs`) holds one flat chain of steps. A
tube bent in two planes is then a union of sweeps, or a fit. Every wall of it is
exact, and DESIGN `[variables.kinds]` says how it is written: flat stretches end to
end, each in its own coordinates (`docs/PATHS-DESIGN.md`, "The open end").

It waits on `work/lathe/a-path-sweep-refuses-a-chain-out-of-one-plane.md`, the
kernel's half. A later stretch's legs are today's legs with the turns before
them added to `heading`, so the kernel needs no new kind of leg.

## Done when

- A document and Python write a path of several stretches, with a corner where
  the plane turns as well as a smooth joint, and sweep along it.
- A point or a direction of one stretch, read in another, refuses at the edit.
- The viewer shows such a path, and its test of whether a section reaches
  inside a corner (`crates/viewer/src/sketch.rs`) counts the turns before it.
