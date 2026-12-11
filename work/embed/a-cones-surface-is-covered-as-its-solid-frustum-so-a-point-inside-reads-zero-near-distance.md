---
id: a-cones-surface-is-covered-as-its-solid-frustum-so-a-point-inside-reads-zero-near-distance
kind: issue
title: A cone's surface is covered as its solid frustum, so a point inside the cone reads near distance zero however far from the surface; Net and Convex read zero inside their hull's box
status: open
opened: 2026-12-06
priority: P2
cost: M
---

Found by the review of PR 8493 (`embed/cover-gauge`), 2026-12-06; filed by
its lane.

## What

`geom::cover::Cover::cone` covers a cone's SURFACE as the solid frustum it
lies in (`Piece::Frustum`, `crates/geom/src/cover.rs`: "The frustum is
measured about the axis and lies at no level about it"). So the cover's
near distance from a point inside the cone, however far from the surface,
reads zero: the same class as the ellipse annulus's zero that
`an-ellipse-arcs-cover-reads-zero-near-distance-anywhere-between-its-semi-axes`
removed. `Piece::Net` and `Node::Convex` read zero anywhere inside their
hull's box by construction (`Near::Net`, `Node::distance_range`'s `Convex`
arm). Each is an under-read, never past the distance: a reader that only
refuses on it loses power and certifies nothing wrongly.

## Owed

First step: find which body, if any, a reader refuses for it. The readers
of a near distance from a point are the ones the cover-gauge PR's table
lists (`topo::splitting::containment::arc_distance_floor`,
`topo::cover::face_nearest` → `census::depth_gap::least_on`,
`sweep::blend::surgery::boxed_reach`, `geom_brep::extent::Locus`,
`topo::cover::holds_points`); a cone face's cover reaches the face-cover
readers (`face_nearest`, `holds_points`). Run the tour walk and the
suites with a cone surface's near reading at an oracle's, and list what
moves. Only then a fix: a frustum's surface lies at a level about its
apex's cone (its distance from the cone's generator lines), which a
point inside reads as a distance like a wall's inner level.
