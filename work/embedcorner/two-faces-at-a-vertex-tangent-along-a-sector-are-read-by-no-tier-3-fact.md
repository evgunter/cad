---
id: two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact
kind: issue
title: Two faces at a vertex whose corners overlap in one tangent plane are the body's tangency, and nothing reads them
status: open
opened: 2026-12-13
priority: P1
cost: M
---

## What

Found weighing PR 9070's list of where the body's tangency occurs
(designers A and B, round 3, both unprompted).

- Two faces that share a vertex and no edge there can have corners
  that overlap in one tangent plane. They are then tangent along a
  whole sector of directions, not one ray.
- DESIGN's body's tangency names this place (the fourth bullet, from
  PR 9070), and `[topology.tiers]` item 3 says tier 3 reads its side
  one order down and keeps it.
- Today nothing reads it:
  - tier 3 ties only pairs of half-edges (`tied_vertex::tied`,
    `crates/topo/src/tied_vertex.rs:100`);
  - its "What is not read" paragraph
    (`crates/topo/src/tied_vertex.rs:47`) covers the edge-and-face
    case (`a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`)
    and does not name this one;
  - the injectivity question has no arm for it.
- Checking each face's edges against the other's corner (the
  edge-and-face case) is not enough. Inside the sector the two faces'
  relative curvature can be indefinite even where every edge bends
  away (designer B).

## Open

- Valid bodies reach this with a shared vertex and no shared edge. Two are
  known: the crossing rims of
  `sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`
  (two cylinders; `tier-3-keeps-no-tie-at-a-lens-node`, "With no edge shared at
  all"), and the cut loft of the last note below (two spline walls).
- What tier 3 keeps: a side over the sector, legal only where the
  relative curvature is definite across it. That follows from item 3;
  it is unbuilt.


## Note (EMBEDGATE, 2026-12-23)

A witness that shares edges is common: the lens at the node of two equal
cylinders (PR 9909, Ev). Its unit,
`tier-3-keeps-no-tie-at-a-lens-node`, builds one reading over the sector
that covers this row too. What stays open here is the reading at a vertex
with no shared edge.

## Note (EMBEDSMOOTH, 2026-12-25): two spline walls reach it with no shared edge

It builds through the public API. The loft of
`crates/sweep/tests/self_intersection_proves_injectivity.rs`'s `lune()` through
three equal sections at heights 0, 0.5 and 1, cut by a plane through
`(0, 0, 0.5)` leaning 0.2 rad about `y`. The lune's two arcs, of radius 1 and
2, leave its corner `(0, 0)` along `+x`, and the plane passes through the
middle section's corners. In the part above, each lower wall keeps a sliver
between the section and the cut, and the two slivers meet at the vertex
`(0, 0, 0.5)` alone. Both are upright on the plane `y = 0` there, on one side
of the section, and their corners are one sector, `x > 0` and
`-x·tan 0.2 < z < 0` (z from the vertex).

**What parts them.** One wall is `y = x²/2` and the other `y = x²/4` to second
order, both free of `z`. So their relative second form is `x²/4`, positive on
every direction of the sector: at its two rims it is `1/2` and `1/2·cos² 0.2`
per metre. That is the one sign over the shared sector that
`tier-3-keeps-no-tie-at-a-lens-node` makes tier 3 read and keep, in the
shape where neither rim is shared. Tier 3 keeps the tie of the two arcs today,
which is the section's rim of the sector alone, and that does not decide the
sheets: with a term `x·z` in one of them the same tie holds and the two cross
inside the sector
(`spline_quadrant_rows::two_walls_tangent_over_a_sector_are_refused_whether_or_not_they_cross`).

The embedding question refuses the pair at the vertex, by the second order and
with nothing spent (`injective.rs`, `tangent_sheets`), as it does with no fact.
The four other pairs of the same body that meet at a vertex alone hold
(`a_leaning_cut_through_a_lofts_section_parts_the_walls_at_its_corners`). When
tier 3 keeps the side, that test's one refused pair is the row to turn.

## What the unit reads, and what stays here (EMBEDGATE, 2026-12-28)

`crates/topo/src/tied_faces.rs` (PR 10175) reads a sector with no edge shared as
any other: both its rims are decided, and the form between them. A witness: a
rod's wall split at a node by its seam, whose far half shares the node alone
with the other rod's wall
(`sweep::all rim_star_nodes::a_wall_split_at_the_node_holds_beside_the_other_wall`).

Of the two bodies above:

- **The crossing rims**: tier 3 keeps the side; the question has no separator
  for the pair
  (`two-walls-tangent-along-a-ruling-share-a-node-alone-and-no-separator-reads-them`).
- **The cut lune loft**: tier 3 keeps no side, `topo::NoSide::SplineFace`, for it
  reads no spline's bend
  (`two-faces-tangent-at-a-vertex-one-a-spline-keep-no-tier-3-fact`). With that
  side kept, the question still needs a separator between two spline carriers.
  That is what this row holds, and
  `a_leaning_cut_through_a_lofts_section_parts_the_walls_at_its_corners` is the
  test to turn.

## Note (EMBEDGATE, 2026-12-28): the lune loft asked again, whole

The loft of the note above, cut by a brick whose top leans through its middle
section by `±atan 0.2`. Each pair of faces was asked alone, on main `4cd384029a8`:

| body | ε 1e-9 | ε 1e-6 |
|---|---|---|
| `loft − brick(−)` | every pair `Embedded` | every pair `Embedded` |
| `loft ∩ brick(−)` | one refused, 11v1/13v3, `SecondOrder` at the vertex: this row | that one, and 6v1/13v3 on the pair budget: `embedsmooth/a-spline-quadrants-rate-off-the-ties-plane-is-read-so-wide-that-a-tied-pair-spends-the-pairs-at-1e-6` |
| `loft − brick(+)` | one refused, 13v3/16v3, `SecondOrder` at the vertex: this row | that one alone |
| `loft ∩ brick(+)` | every pair `Embedded` | every pair `Embedded` |

The walk over the pairs was capped at 8,000 splits, and 6v1/13v3 was asked again
at the full 65,536. The run at 1.37e-12 is not finished.

**On the gate all four cuts are refused**, and at `Departure` (`d6d08aa5c89`):
its tree is older than PR 11171, which parted the other pairs. Its next merge of
main brings that. What is lost after it is this row's one pair, and PR 10175 does
not cure it, since it keeps no side for a spline face.
