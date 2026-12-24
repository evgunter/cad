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
refuses `VertexDisagreement` with a gap of 0.846 m. Moving one wall of it alone
parts a corner on four surfaces, and rightly refuses
(`offsetting_the_mitred_wall_alone_parts_its_corner`). A shell moves every wall, so
that reason does not carry over.

The cause is not found. An equal tee and an equal cross, whose rods run past each
other, do shell (`shell_pipe_tee::an_equal_tee_shells_closed_and_open`), so what is
particular here is the corner where the mitre meets the cutting plane and a cap.
