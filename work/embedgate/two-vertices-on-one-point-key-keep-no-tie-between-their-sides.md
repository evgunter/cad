---
id: two-vertices-on-one-point-key-keep-no-tie-between-their-sides
kind: issue
title: Tier 3 keeps no tie between the sides at two vertices that stand on one point key
status: open
opened: 2026-12-23
priority: P1
---


## Finding

The at-rest question reads two vertices as one shared vertex where they stand on one point key, or where a contact record ties them (`clearance::PointTies`). Tier 3 pairs only the sides that leave one vertex (`tied_vertex_errors`, `crates/topo/src/tied_vertex.rs`), and tier 3′ the sides across a recorded pair (`ties_across`, same file). So two sides that leave two vertices on one point key along one ray keep no tie, and a reading held to one refuses.

Witness: `sweep::all a_split_through_a_wrap_edges_vertex::a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`, its A ∪ B. Vertices `20v1` and `21v1` stand on one point key and the body carries no record. `20v1` holds two straight edges and `21v1` the hole's two rim arcs, each straight edge along one arc's ray. The question refuses at `20v1` (`Departure`).

The same body may still refuse with the ties kept: each straight edge also has an end outside the other wall's corner (`a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie`).

## Fix

`ties_across` reads every two vertices of a class that holds a recorded one, a point-key mate among them. Let it read a class with no recorded vertex too, the distance between its vertices zero. It reaches every body with such a pair, so it wants its own census. Next to it: `a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate`.
