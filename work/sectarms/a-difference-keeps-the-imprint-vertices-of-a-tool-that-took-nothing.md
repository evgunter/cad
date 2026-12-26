---
id: a-difference-keeps-the-imprint-vertices-of-a-tool-that-took-nothing
kind: issue
title: A solid less one that only touches it keeps the touch's vertices on its edges
status: open
opened: 2026-12-25
priority: P2
---


A solid less one that stands on it and takes nothing from it is the solid, at
its own volume, with vertices on its edges where the other's corners stood.

## Seen

The plinth is a square loft, the boss a loft on part of its top at the rim
(`crates/sweep/tests/walls_that_share_a_side.rs`, `plinth` and
`boss(0.2, 1.0 + 0.5 ε)`). `plinth − boss` has 6 faces, 14 edges and 10
vertices; the plinth has 6, 12 and 8. The volume is the plinth's, and the body
is valid at tier 3. The same at ε 1e-9, 1e-6 and 1.37e-12.

A later operation meets each split edge as two. The union's form of this, on a
tube's seam rulings, is closed
(`work/tang/a-union-keeps-valence-two-vertices-on-the-tubes-seam-rulings.md`),
so what drops such a vertex there may serve here.

## Done when

The difference has the plinth's own 6 faces, 12 edges and 8 vertices.
