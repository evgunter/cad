---
id: a-divided-straight-edges-middle-is-placed-off-a-touchs-arc
kind: issue
title: A straight edge that starts off its zero has its middle placed at the wrong point of a touch, and two faces that only kiss read as sharing interior
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-24
---

Found by the review of PR 10752, by reading, and reproduced there.

`census.rs` `shared_interior_witness` asks whether two faces on one carrier
share interior, and takes each edge's middle as a probe. Where the middle
lies on the other face's boundary, `touch_holding` asks whether a touch's arc
holds the middle's parameter. The arcs run on the parameter that
`straight_edge::carrier_read` hands out, which starts at the edge's first
vertex; the probe carried the one the edge stores. The two differ on every
straight edge that starts off its zero, as the later piece of any divided one
does.

A unit half disc whose diameter is divided at its centre, and a disc piece of
radius 0.05 that kisses the later half at its middle, within the arc over
which the two are 0.9 eps apart: `face_interiors_meet` answered that the two
share interior. They touch at a point. The earlier half, whose stored
parameter starts at zero, answered right. This is the reader's answer; no
operation was driven to it.

Closed: the probe takes its parameter from `carrier_read`. The row is
`census::arc_interiors::a_divided_edges_midpoint_answers_as_the_touch`.
