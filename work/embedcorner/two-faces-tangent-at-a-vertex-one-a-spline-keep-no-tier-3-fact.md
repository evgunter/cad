---
id: two-faces-tangent-at-a-vertex-one-a-spline-keep-no-tier-3-fact
kind: issue
title: Tier 3 keeps no fact of two faces tangent at a vertex where one is a spline's
status: open
opened: 2026-12-23
priority: P1
cost: H
---

## Finding

Tier 3 reads which side two faces tangent at a vertex stand on over the
sector their corners share (`crates/topo/src/tied_faces.rs`), from each
face's normal curvature there (`bound_side::FaceBend::section`). A spline
face has no certified one (`FaceBend::Fitted`), so a pair with a spline in it
keeps no fact, whatever its rims are, and the embedding question, finding
none, refuses naming the vertex.

## Why P1

A pair with no side kept is refused by the embedding question once the
at-rest gate asks it (`work/embedgate/the-at-rest-gate-certifies-embedding.md`),
and until then nothing refuses it. Ev, on PR 10175 (2026-12-23), accepted that
silence as a transitional state "as long as actually fixing it is at least
P1".

## Repair shape

Read a spline chart's second jet at the corner as an enclosure, as check 4
reads a spline's wedge along an edge (`geom_brep::edge_wedge`), and give
`FaceBend` that form. Where the corner is on a side the chart collapses, the
jet says nothing and the pair stays with no fact.

A body to turn: the lune's loft cut by a leaning plane through its middle
section, whose two slivers are both splines
(`sweep::all self_intersection_proves_injectivity::a_leaning_cut_through_a_lofts_section_parts_the_walls_at_its_corners`,
`two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`).
