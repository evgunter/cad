---
id: does-tier-3-prime-refuse-a-ties-edge-lying-in-a-face-across-two-vertices
kind: issue
title: Whether tier 3′ refuses an edge that lies in a face at a record's two tied vertices is not known
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P1
cost: M
---

## The question

An edge `e` leaves a vertex along a face, inside the face's corner there. At
one vertex tier 3 reads it (`crates/topo/src/edge_in_corner.rs`): it decides
the edge's bend off the face, or hands on that the edge lies there, or refuses.
Where `e` starts at another vertex, tied to the face's by a record, that module
does not read it. Its doc leaves the pair to tier 3′, as a tie of the solid with
itself. Whether tier 3′ then refuses an `e` that lies in the face was not
checked, on a body or in the code.

## Why it matters

The embedding question holds a tangency to tier 3's fact of it (`tie_parts`,
`crates/topo/src/injective.rs`). Merge 6 takes the length out of that reading
and leaves a sign and a depth
(`work/embedgate/merge-six-readings-that-ask-a-length.md`, ruling 3). An edge
that lies in the face, off it only by a rounding, may then read a strict sign.
At one vertex `edge_in_corner` stands behind the reading. At two nothing is
known to, so merge 6 refuses a tie across two vertices there.

That refusal costs a body that builds today:
`tied_vertex::across_rows::a_tie_at_a_cut_rims_own_vertex_is_found` goes red
with it. Hence P1.

## What is owed

A body: a face with a corner at `V`, and an edge from a second vertex within ε
of `V`, tied to it by a record, that runs inside the corner and curves within
the face's plane, off it only by a rounding. It is to be built, turned off the
axes, at three ε, and finished with the two vertices' record and no record of
the edge on the face.

- If the finish names the edge on the face, that refusal is what the question
  can lean on, and merge 6's ruling 2 can be lifted.
- If it finishes, that is a coincidence no gate reads.

## Answer (2026-12-28)

Tier 3′ refuses it, at the sides of the tied point (`census::ties::tied_point_sides`), with a record or on a point key alone. Read of `census::self_ties` at 1e-9, 1e-6 and 1e-12, at rest and turned off the axes:

| body, one solid | sides |
|---|---|
| a brick standing on one edge on a block's top, the edge along the tangent of a circle imprinted there | refused undecided, `Curved(Unreadable)` |
| the same, the edge off the top by a rounding, or by half the band at its far end, either way | the same |
| the same, the edge rising from the top at 0.3 rad | rests, and no tie |
| the same, dipping into it at 0.3 rad | crosses, and no tie |
| a drum standing on the unit drum inside its rim, its floor on the top | refused undecided, `Degenerate` |
| the same drum outside the rim | rests, tied |

**It is the edge's lying in the face that refuses, not the tangency.** The drum outside the rim is tangent at the point as the one inside is, and rests. A tie needs one of its two edges curved, and that edge's ray lies on a bound of the other's face, so the link reads the point one order down (`link::second_order::parts`). There an edge in the face has its point on the face's own sheet, past the rim's point: neither sheet misses the other, and a reading the band leaves open refuses as well. The drum is refused a step earlier, its floor and the top being two planes on each other (`slit`).

So where tier 3′ reads the sides at a tied vertex, an edge that lies in the face there does not finish, and the question can lean on that. This is argued from the code for any body and measured on the bodies above.

Merge 6 lifted its refusal on that. Run on its branch at 1e-9, 1e-6 and 1.37e-12:

- the two tied vertices: `tied_vertex::across_rows::an_edge_in_a_face_at_two_tied_vertices_is_refused_at_its_sides`;
- a vertex tied inside an edge (`tied_vertex::ties_at_feet`), over the same slopes: `tied_vertex::across_rows::an_edge_in_a_face_at_a_vertex_tied_inside_an_edge_is_refused_at_its_sides`;
- the drum on a drum, rims touching at both rims' own vertices, is embedded again (`a_tie_at_a_cut_rims_own_vertex_is_found`; run at 1e-9).

What was read is `census::self_ties`, whose sides the gate takes, and not a whole finish: the block is refused for its imprinted circle first.
