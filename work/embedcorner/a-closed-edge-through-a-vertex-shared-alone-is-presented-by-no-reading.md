---
id: a-closed-edge-through-a-vertex-shared-alone-is-presented-by-no-reading
kind: issue
title: A closed edge whose one vertex is the shared cell alone is presented by no reading: sharing refuses it beside the shared vertex
status: closed
opened: 2026-12-04
priority: P2
cost: M
closed: 2026-12-06
---


## Finding

A closed edge whose one vertex `V` is the pair's shared cell alone is
read by no presentation. `present_chart` drops a seam from the cell's
walls (`seam`: an edge used twice is no boundary), so the cell holds the
closed curve alone, and `present_curved` refuses it `Local` because
`sharing` refuses a curve that is not shared beside a shared vertex.
`corner_of` and `through_of` make no corner of a closed edge
(`re.ends[0] == re.ends[1]`).

Built and measured on `embedcorner/closed-curve-vertex-alone-measure`
(`84b7973b`, merged there): the join read as a corner of the edge with
itself, `through_of`'s conic span centred on `V` over the whole curve,
the zero the curve `past` `V`, the join's G1 decided at the band
(`join_smooth`). It presents the bore wall of the plane touching a bore
rim as `Of(Curve(past = V))` at every depth.

## Why it is not needed for the witness

The carrier arm's second-order outcome (`tied_corner`, PR 8191) reads
that pair through the wall's carrier, with the wall unpresented. A pair
needs the wall presented where no face has a carrier the arm reads, or
where the touching face bends into the bore more tightly than the rim,
so that the carrier outcome's sign agreement fails while a reading of
the wall against the touching face would part them.

## What a fix needs

The join reading above, its G1 pinned by a near miss (a closed span a
band past a whole turn), and the reading that parts the presented pair.
Witness to build: the cap's edge bending into the bore more tightly
than the rim.

## Closed (PR 8191)

Built as `join_of` (`crates/topo/src/injective.rs:8867`), `join_smooth`
(`:8899`) and `through_of`'s join branch (`:7328`), and read by the tie
reading's curve side (`tied_curve`, `:2010`).
- **G1** is pinned by
  `crease_rows::a_closed_edge_whose_join_is_not_smooth_is_not_read_through_it`.
- **The rest of the join's guards** are pinned by
  `crease_rows::a_closed_edge_beside_the_vertex_or_turned_back_is_no_join`:
  its ends at the vertex, its end tangents not opposed, and its carrier
  one simple conic, which `past_read` needs.
- **The join is load-bearing** on the 16 cap × wall asks at the bore
  (mutant `mjoin`).
