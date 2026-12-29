---
id: a-spline-join-beside-another-carrier-has-no-far-parameter
kind: issue
title: A join that keeps a spline refuses JoinCarrierUnsupported where that spline ends before the other edge does, and an OnPair one wherever the two nets differ
status: open
opened: 2026-11-03
priority: P2
cost: M
refs: [joining-a-spline-carrier-is-unbuilt]
---

Filed by the spline-join lane (`splice/spline-join`), as the residue of
`joining-a-spline-carrier-is-unbuilt`.

## What

The curved join (`topo::boolean::edge_join::joined_spec`) states the
joined edge on the kept edge's own carrier. Its first rung carries the
far parameter (`carried_far`): where the killed edge lies on the kept
edge's very carrier, compared by content, and stands at the kept edge's
parameter at the vertex, the killed edge's own far end parameter is the
joined edge's. Where the carriers differ, the far parameter is read off
the kept carrier instead: its period for a closed join,
`Curve3::param_near` for an open one. A spline had
neither when this was filed (the 2026-12-25 section says what reads one
now), so a kept
spline beside a piece on another carrier of the same locus refuses
`BooleanError::JoinCarrierUnsupported { carrier: Nurbs, .. }`. The
piece can be a line, a circle or another spline. The kept spline does
not crease at the vertex; a piece that creases there takes the killed
role (`crease_at`), as the witness's clamped piece does.

## Reach

Nothing produces it through the public boolean or any finishing door on
main. A split restates its parent's carrier verbatim, so its two
children always carry. Section chords are clamped pieces, so they
crease at both ends and their vertex stands. The one witness is
construction: a spline edge split, with one child restated on a
carrier of other values
(`crates/sweep/tests/a_split_edge_joins_back_on_its_carrier.rs`,
`a_spline_beside_a_piece_of_another_carrier_refuses_typed`, and
`join_door_is_whole.rs`).

A closed spline's seam vertex is not this row's either: both ends of
the carrier are its clamped domain ends, so both edges crease there and
the vertex stands (`crease_at`). No row reaches that vertex as
joinable.

## What it would need

A parameter on the kept spline for the killed piece's far end: a
certified foot on the spline (a projection with its interval), or the
two pieces restated as one spline. P2 until a producer reaches it.

## 2026-12-25: the public boolean reaches it, and most of it is built

PR 10717 (and PR 10303 before it, off spline walls) made every section
chord its section's whole curve, so a chord no longer ends at a site and
"Reach" above no longer holds. Two joins refused through the public boolean
that built before (`crates/sweep/tests/a_vertex_beside_a_lofted_wall_joins.rs`):

- a chord beside a cap's line, where the chord was kept. The join keeps the
  closed form now (`edge_join::kept_edge`);
- two chords of one section whose nets part in the last bit, the plane being
  reached from two operations. Every station of the killed edge is read on the
  kept net now, the far end last (`edge_join::Piece::spans`).

What is left refuses typed, and no public boolean was seen to reach it:

- neither spline runs on over the whole of the other. Where one does it is
  the one kept, whichever the arena lists first
  (`edge_join::only_the_first_reaches`). Where neither does, which typed
  refusal comes back can turn on that order: a net short by an amount in the
  band reads undecided, and one short past it reads unsupported, and the join
  reports the edge it would have kept;
- a closed join of two splines whose nets differ;
- an `OnPair` edge beside another with a spline between them
  (`edge_join::one_carrier`), whose readings would have to tell a station
  past a spline's end from one off its curve.

## 2026-12-29: two images in one chart meet it too

A `Chart` edge on a spline beside one on another statement, in the chart of
their two faces' one surface, refused as an image that did not derive before
its carriers were read. It is read now (`edge_join::spline_corner`): a corner
stays, and two that run on into each other refuse here. The witness is
construction still
(`a_spline_seam_on_a_round_wall_is_cut::a_ruling_that_a_spline_carries_on_refuses_to_join`).
