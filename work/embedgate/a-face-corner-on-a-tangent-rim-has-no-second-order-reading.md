---
id: a-face-corner-on-a-tangent-rim-has-no-second-order-reading
kind: issue
title: A face's corner that a record ties inside a rim tangent to the face refuses, since no tie says which side of the face the rim goes to
status: open
opened: 2026-12-28
priority: P2
---

## Finding

A valid body refuses `EmbeddingUncertified { refusal: TangencyUnread { of: Second } }`: a plate with a foot under its right half, and a rod standing against its side, joined off the line. The side's face has a corner of three quarters of a turn at (0, 2, 0), where the foot begins, and that corner stands inside the rod's lower rim. The rim is tangent to the side there, and to its right it leaves along a ray inside the corner. A vertex–edge record ties the corner to the rim, and the touch line of the two walls ends at it.

Pinned by `a_touch_line_ties_two_faces::a_touch_line_that_ends_at_a_corner_is_read_at_its_link` (`crates/sweep/tests/a_touch_line_ties_two_faces.rs`). The link at the corner reads it.

## Why

The question holds two faces tangent at a shared vertex to tier 3's reading of how they part (`EngineRefusal::TangencyUnread`). Tier 3 keeps an edge's side off a face at a vertex of its own. The rim has no vertex here. The record's tie makes the corner a vertex of it, and that tie brings no side.

## Next

Where a record ties a vertex inside an edge, read which side of each of the vertex's faces the edge goes to, one each way along it, and keep it with the tie. `edge_in_corner` has the readings. The tie of an edge that touches a face at a point inside both needs the same (`the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid`), so do this after it.
