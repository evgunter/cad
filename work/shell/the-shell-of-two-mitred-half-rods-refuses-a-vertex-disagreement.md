---
id: the-shell-of-two-mitred-half-rods-refuses-a-vertex-disagreement
kind: issue
title: the shell of two equal rods united at a mitre refuses a vertex disagreement of 0.846 m
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by `shell/marched-moved-edge`.

`topo::shell` of the `A ∪ B` fixture of `crates/sweep/tests/crossing_equal_rods.rs`
(two rods of radius 1 m that meet at a mitre and are cut on a plane through it)
refuses `VertexDisagreement`, with a gap of 0.846 m for a wall of 0.05 m.

The refusal is right about the corner. The mitre's ellipse ends on the cutting
plane and on a cap, so that corner lies on four surfaces: both walls, the plane
and the cap. A shell moves all four, and the four moved surfaces share no point:
the corner read on the walls and the plane, and the one read on the walls and the
cap, stand 0.84606 m apart. Moving one wall alone parts the same corner
(`offsetting_the_mitred_wall_alone_parts_its_corner`). An equal tee and an equal
cross, whose rods run past each other, have no such corner and shell
(`shell_pipe_tee::an_equal_tee_shells_closed_and_open`).

A fix splits the corner in two, joined by a new edge between the two surfaces of
the four that still meet there.
