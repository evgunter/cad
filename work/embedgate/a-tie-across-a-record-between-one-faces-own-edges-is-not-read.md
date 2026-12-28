---
id: a-tie-across-a-record-between-one-faces-own-edges-is-not-read
kind: issue
title: A tie across a record between two edges of one face is not passed to the readers of its lens or horn
status: open
opened: 2026-12-24
priority: P3
---


## Finding

Tier 3′ keeps the ties between the sides at two vertices a contact record makes one (`tied_vertex::ties_across`). `FaceFacts::ties` (`crates/topo/src/rest_facts.rs`) hands the question those that part a face from another, and leaves out one between two edges of the face itself. The readers it would reach are those of a face's own corner: `LensVertex::tied` in `crates/topo/src/injective.rs`, for a lens or a horn whose two edges leave two recorded vertices.

It is a narrowing: such a corner is not presented there, so a pair at it refuses or splits. No row reaches one. A face with it holds two of its own vertices on one touch, for example a wall between a parallel and an ellipse tangent to it.

The same holds of two vertices on one point key, whose ties are kept since PR 10500.

## Fix

Pose such a body. If the lens reader's argument holds with its two edges up to ε apart at the touch, pass the tie on; if not, say what it would need.
