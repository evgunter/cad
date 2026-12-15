---
id: the-one-divisions-frustum-and-wide-notch-moves-are-untraced
kind: issue
title: Two moves of the one division are untraced: the cut frustum's thin-triangle count 165 → 166, and why the wide-notch wall's first triangulation skips the sliver column
status: open
opened: 2026-12-15
priority: P4
cost: M
---


Two meshes the one division (PR 9351) moved. Each is re-baselined, but its cause has not been traced.

- **The cut frustum** (`mesh::all winding_rows::the_cut_frustum_meshes_with_thin_triangles_resolved`): 165 thin triangles become 166, and the least height goes from 7–8e-10 m to 3.5e-10 m (about 2e5 allowances). A trace would run a side-middle probe on both trees: list each thin triangle's corners against the rims' chord points and the division's lines, as was done for the rowless walls.
- **The wide shallow notch** (`common::rowless::walls`, δ 1e-3, face 3v1): two points are inserted, at θ 0.31099, z −0.25 and 1.75. Traced so far: each is the middle of a side from the notch's corner (0.35650, 1.5) to the line 0.26549 on one rim. The division (step 2π/71) lays a point at 0.35398, which is 2.8% of a step short of the rim end 0.35650 and past the merge, so the column between them is a sliver. Not traced: why the first triangulation joins the corner past that sliver column to the 0.26549 line. A trace would log the face's first CDT, before any correction round, and read the Delaunay test on the sliver's triangles in the lattice metric.
