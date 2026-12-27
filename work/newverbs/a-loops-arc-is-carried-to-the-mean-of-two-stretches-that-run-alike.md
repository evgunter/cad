---
id: a-loops-arc-is-carried-to-the-mean-of-two-stretches-that-run-alike
kind: issue
title: On a loop with a waist, the place an old arc is carried to is the mean of two stretches that run alike, a quarter turn off
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`carried_alike` (`crates/topo/src/offset_derive.rs`) says where an old arc's
middle goes on a loop: the mean of the loop's points, each weighed by how
nearly the loop runs there as the arc does. A convex loop runs each way once.
A loop with a waist runs some ways twice, and the mean then falls between the
two stretches.

A review of PR 11527 asked it alone: over a quarter turn away for 80 of 1,280
arcs of a kidney, and for 80 of 1,280 of a figure near a node, though the
loop had not moved. None on a 20:1 oval or on a bean. In whole bodies cut
near a node or at a thin waist, all 90 answers served were right, so refusing
wherever two stretches run alike would lose right answers. No wrong body is
known.

The place is where the arc's feet are looked for (`feet_of_span`), and where
a component's sense is read (`continuing_at`). A way out: take the stretch
that the old loop's own arc length puts the arc on, and not a mean.
