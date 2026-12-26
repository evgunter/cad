---
id: a-loop-joint-reads-a-crease-that-is-flat-at-its-vertex-as-a-corner
kind: issue
title: A loop's joint reads a crease that is flat at its vertex as a corner
status: open
opened: 2026-12-26
priority: P2
cost: E
---


`topo::face_loop_joints` (`wedge_of`, `crates/topo/src/loop_joints.rs`) says of each vertex of a face's loop whether the loop turns there or runs on. It answers by the class of the third edge, the one between the two walls: a crease is a `LoopJointKind::Corner`, by its stored description or by the fold.

A crease is a class of the whole edge (C7, `crates/geom-brep/README.md`). It says that the two walls part past the band somewhere along the edge and lean back by more than ε nowhere. It says nothing of the vertex, where the walls may lie flat: a loft from a circle to a square has such edges, creased at the square and flat at the circle. There the circle's loop runs on smoothly through the joint, and the reader says `Corner`.

**Consequence.** Nothing in the kernel asks this reader, only `editor-core`'s tests of it, and no rim that they read has a crease flat at its vertex. The first caller that picks out a loop's smooth runs by it would break the circle at each strut.

**What would close it.** The angle at the vertex, which the third edge's walls state there: a joint is a corner where they part past the band at that end of the edge, tangent where they lie within it, and unread between. The stored description is then no answer by itself, as an `Intersection` is what a crease flat at one end stores.
