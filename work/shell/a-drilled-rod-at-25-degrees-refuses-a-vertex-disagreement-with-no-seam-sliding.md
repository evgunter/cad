---
id: a-drilled-rod-at-25-degrees-refuses-a-vertex-disagreement-with-no-seam-sliding
kind: issue
title: A cross-drilled rod shelled at one seam pose refuses a vertex disagreement, with no seam sliding
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: shell/drilled-rod-vertex
---

A review of PR 10381 found it. Rod R 10 mm less a through hole of radius
1.5 mm crossing at 25°, both seams at 0, shelled by 2.5 mm: the offset
door refuses `VertexDisagreement`, 4.7 mm, though no seam slides past
anything. At two other seam poses the same body shells
(`crates/topo/src/replace_face.rs`).

The cause was not found. It is a refusal and not a wrong body, and it may
be a false one: the inset rod and the widened hole still cross as before.
Trace which of the two readings of the corner is off, and by which root.
