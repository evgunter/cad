---
id: a-fold-inside-a-flush-edge-is-no-change-to-the-reading-that-parts-edges
kind: issue
title: A face that turns over inside a flush edge is no change to the reading that parts edges
status: open
opened: 2026-12-28
priority: P2
---

By reading, not run.

`WedgeWalk::changes` (`crates/geom-brep/src/edge_wedge/change.rs`) gives the places
where an edge has to end, and `crates/geom-brep/README.md`, C7 has it tell a crease
that goes flat from a fold and from a pinch. It reads crossings alone
(`crates/geom-brep/src/contact/change.rs`, `changes_of`), so along an edge whose
faces touch throughout it answers that there are none, also where one of them turns
over inside it. A loft's edge is then built whole.

Check 4 refuses that edge as `MixedStations::Fold`, so no such body stands: what is
wrong is where it is said, and that the edge's builder is told there is nothing.

**The fix**: `changes` asks `contact::sides_along` where every piece touches, and
answers a `Leaving::Turns` as it answers a pinch.
