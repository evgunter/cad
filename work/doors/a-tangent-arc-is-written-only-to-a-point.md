---
id: a-tangent-arc-is-written-only-to-a-point
kind: issue
title: viewer: a path's tangent arc ends only at a point, so an edit to an earlier leg changes its bend
status: open
opened: 2026-12-24
priority: P3
cost: M
design: true
refs: [a-paths-corner-is-rounded-only-by-rewriting-its-steps]
---

Left over from PR 10516, which made a path's next step go on by a length
or an angle, so that an edit to an earlier leg carries the later ones
along.

**What happens.** `tangent arc to` holds a target and nothing else
(`verb TangentArcTo(Target<T>)`, `crates/profile/src/path/program.rs:1506`).
When an earlier leg is turned or lengthened, the arc still ends where it
did, so its radius and its sweep are what change. On a swept path the
radius can then fall under the section's reach, and the sweep refuses it.

**What a person can do today**: `continue smoothly` and then `arc`, by
radius, side and sweep. It is as smooth, and it follows the leg before
it. The verb menu does not say that the two differ in this.

**The question**: whether `tangent arc to` gains a form by radius and
sweep, which would be a second spelling of those two steps, or whether
the menu says which of the two follows an edit.

**Done when** a person who picks a tangent arc from the menu can have one
that keeps its bend when an earlier leg moves, or is told there how to.
