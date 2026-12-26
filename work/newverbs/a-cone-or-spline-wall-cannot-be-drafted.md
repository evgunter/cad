---
id: a-cone-or-spline-wall-cannot-be-drafted
kind: issue
title: A wall that is neither a plane nor a cylinder cannot be drafted: it becomes a ruled surface
status: open
opened: 2026-12-23
priority: P2
cost: H
---

`docs/DRAFT-DESIGN.md`: a drafted wall that is neither a plane nor a
cylinder along the pull is a ruled surface. `topo::draft_faces` refuses
one with `DraftError::WallKind`, naming its kind
(`crates/topo/src/draft.rs`, `selection`). A cylinder that leans from the
pull, or that the neutral plane cuts askew, is such a wall too, and
refuses with `DraftError::RoundLeans`.
