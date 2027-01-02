---
id: a-cylinder-wall-drafts-into-a-cone
kind: issue
title: A cylinder wall cannot be drafted: it becomes a cone, and topo::draft_faces takes plane walls alone
status: dispatched
opened: 2026-12-23
priority: P1
cost: H
---

`docs/DRAFT-DESIGN.md` DR1: a drafted cylinder is a cone about the same
axis, through the circle it meets the neutral plane in. `topo::draft_faces`
(`crates/topo/src/draft.rs`, `selection`) refuses the wall with
`DraftError::NotPlanar`, naming its kind.

What it needs beyond the new surface: the edges of the wall become a
cone's sections (a circle where the neighbour is square to the axis, a
parabola or a hyperbola where it is not), and DR1 names the consumers
that do not certify those arcs yet. Only a cylinder whose axis runs along
the pull keeps one angle all round; the others are
`a-cone-or-spline-wall-cannot-be-drafted`.
