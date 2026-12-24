---
id: a-face-whose-closed-rim-and-tangent-curves-meet-at-one-vertex-is-read-by-neither-side
kind: issue
title: At a vertex a closed rim starts and ends at, with other curves leaving along its tangent, neither the plane face nor the wall is read, and the pair refuses across the rim
status: open
opened: 2026-12-24
priority: P1
---

## Finding

Three `sweep` tests on the gate refuse `Uncertified { shared: Edge, arm: Departure }` between a plane face and a hole's wall, across the hole's rim:
- `a_split_through_a_wrap_edges_vertex::a_split_through_a_hole_walls_strut_vertex_keeps_one_face_where_the_piece_goes_round`, 16 of 48 poses;
- `a_split_through_a_wrap_edges_vertex::a_plane_tangent_to_a_holes_rim_at_a_vertex_splits_sound`, 32 of 48;
- `a_split_through_a_wrap_edges_vertex::a_boolean_tangent_to_a_holes_rim_at_a_vertex_builds_sound`, 4 of 48.

Traced for the first test, `f64`, default ε, at 2fe73244fa4 (all 16 poses); the other two are the same pairs of kinds and were not traced.

**The place.** The hole's rim is one closed arc, so it starts and ends at one vertex `V`. The cut is tangent to the rim there. On the plane face a line leaves `V` along the rim's tangent. On the wall the cut's two ellipse arcs do. So each face passes `V` between curves that share one tangent, and at least twice.

**The exit.** The first cell asked, the whole of each face, is refused at once: `injective::first_order` finds both faces stuck at `V` (`stuck_together`), each presented `Structural` there, and no lens. Nothing smaller is asked.

**The body is valid.** Each test checks its volume in closed form, and the poses the gate builds agree with it.

## What is missing

A reading of a face at a vertex its rim passes more than once where the edges are curves. The sectors read such a vertex for line edges alone, and the horn readings take one corner of two arcs. Whether a corner a visit, each a horn, is enough was not tried.
