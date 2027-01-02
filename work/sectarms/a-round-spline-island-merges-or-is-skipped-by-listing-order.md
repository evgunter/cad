---
id: a-round-spline-island-merges-or-is-skipped-by-listing-order
kind: issue
title: A round island in a spline face is merged or skipped by which of the two faces is listed first
status: closed
opened: 2026-12-25
priority: P2
cost: M
closed: 2026-12-29
---

Found by PR 10732's pose sweep and its delta review.

## What

An answer that hangs on which face a class lists first is a defect, even
where every body it can give is whole.

The pose is `round_islanded`
(`crates/topo/src/merge_faces_spline_rows.rs`): the unit cube, its flat top
a spline, with a round island in the top. The island's rim is one closed
quadratic edge at one vertex. The island is moved onto a second record that
holds the same net, and the two faces are one glued class.

| Listed first | Outcome | Faces, edges, vertices | Volume |
|---|---|---|---|
| the top | the run is skipped, `Op`, `PcurveMint`, `SplineChart` | 7, 14, 10 | 1 |
| the island | the island dissolves | 6, 13, 9 | 1 |

It is so at 1e-6, 1e-9 and 1.37e-12, whichever of the two records the rim
is described on. The row
`a_round_islands_rim_is_no_placeholder_while_it_is_withheld` holds both.
With both faces on one record from the start, the run is skipped.

Main at e9f793988f does the same where the rim is described on the record
that is kept, and refuses the call where it is not.

**One class can treat two like runs differently.** With two such islands at
one place in one class, listing a top first skips that top's island and
dissolves the other. Listing an island first dissolves both. Both bodies
have volume 2.

## Why

The kill of the rim leaves a lone vertex's ring, which
`Body::delete_lone_ring` (`crates/topo/src/strut.rs`) deletes by a `mekr`
bridge and a `kev`. The bridge adds half-edges to the kept face. Where that
face's rows are complete on a spline chart, `site_walks`
(`crates/topo/src/pcurves/site.rs`) refuses `SplineChart`. A face that the
act moves onto the class's record stores no row until the body is finished,
so there the bridge asks for none. Which face is moved is decided by which
is listed first.

## What done is

The island dissolves in every listing, and on one record. The bridge is
deleted in the next step, so it needs no row: a lone vertex's ring could be
removed by an operator that mints no edge, or the bridge could go through a
door that owes no row, as `Body::ring_vertex` does for a pierce's strut.
The row above then asserts one body.

`a-fate-cut-into-a-complete-spline-face-refuses-spline-chart` meets the same
refusal, but its cut is a real edge that stays, so its answer is another.

## Closed 2026-12-29

`Body::delete_lone_ring` mints no bridge any more, so nothing asks for a row
and the island dissolves in every listing, on two records and on one, to one
body. The row is now
`merge_faces::spline_rows::a_round_island_merges_whichever_face_is_listed_first`,
and holds the five orders to one body of volume 1.
