---
id: a-solid-with-every-corner-on-another-is-not-placed-by-its-edges
kind: issue
title: Tier 3 prime cannot place a solid whose every corner lies on another solid, though its edges leave it
status: open
opened: 2026-12-26
---


## What

Tier 3 prime decides whether one solid of a body is inside another by placing the vertices of each against the other's material (`crates/topo/src/census.rs`, `backstop_instance_containment`). Where every vertex of one lies on the other's boundary, nothing is left to place it by, and the pair is left undecided: `CensusUndecidable`, "every corner of one lies on the other's boundary".

## The pose

A torus of one face (major radius 2, minor 0.5) that stands on a plate, with its one vertex at the lowest point of the tube. The union builds at the closed form and passes tier 3, with the circle and its vertex on record against the plate's face. `validate_pseudomanifold` on those records then answers the finding above, for the two solids. The same torus with its vertex elsewhere, or as two or three faces, passes. Pinned in `crates/sweep/tests/a_donut_touching_a_plane_on_its_seams.rs` (`a_donut_on_a_table_unions_with_its_touch_on_record`).

## What a fix owes

A witness that is not a vertex. A point inside an edge that no record or finding names would do: here the torus's meridian leaves the plate at once. A point of a face would serve a solid whose edges all lie on the other.
