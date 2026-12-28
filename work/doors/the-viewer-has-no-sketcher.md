---
id: the-viewer-has-no-sketcher
kind: issue
title: The viewer has no sketcher: a profile is drawn, but cannot be constrained
status: parked
opened: 2026-12-23
priority: P2
cost: X
blocked_on: [a-sketch-has-no-constraint-solver]
points: 30
---

## What

`crates/viewer/GUI-DESIGN.md:44` rules its shape: a document of its own,
one level down, whose commit is one recipe edit. It waits for the
solver.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A profile can be drawn, constrained and committed as one edit.
