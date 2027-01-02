---
id: a-crossing-between-the-two-ends-of-an-edge-that-the-plane-holds-is-read-at-neither
kind: issue
title: A plane that crosses an edge between two ends that it holds is refused, since neither end reads the crossing
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Found by drawing for PR 11970 (BOXFINISH, 2027-01-02), and on main as well.

A convex edge of 0.1 or 1 m lies in the split's plane to the band. Its one end is up to 0.9 of the band's zero over the
plane, and every other edge there goes up. Its other end is as far under, and every other edge there goes down. Each side
of the plane is read, one at each end. The section crosses the edge between them, and that crossing is no vertex's: rule
(b) (`splitting::rules::apply_rule_b`) puts the edge above at the one end and below at the other, so neither has a
change round it, and no null edge is minted.

The split refuses, and answers no pose wrong. Where the section has other crossings, the join finds one
without a partner. Where each of its crossings is such a one, nothing cuts the body, and the finish finds vertices of
both sides in one part. Both come out as `SliverSector` at an end of the edge (`neighborhood::short_side`,
`neighborhood::changes_between`). The documents are the two bodies of
`a_crossing_between_a_held_sides_two_ends_refuses_by_name`, in
`crates/topo/tests/a_short_side_in_the_plane_says_nothing_of_its_corner.rs`.

## Measured

Both normals, on 6d03ca24288 against main at a0908562bb8, by volume, none wrong on either and none lost:

| | ε 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| A roof with one such edge, 460 cuts: right | 56 | 88 | 0 |
| refused, `SliverSector` at the edge | 344 | 312 | 400 |
| refused, `SliverVertex` | 60 | 60 | 60 |
| Main, on the 292 of them whose body it builds: right, the same ones | 56 | 88 | 0 |
| refused, `UnpairedCrossings` | 200 | 168 | 256 |
| refused, `SliverVertex` | 36 | 36 | 36 |
| A flat three-sided hill cut through three such edges, 36 cuts: refused | 36 | 36 | 36 |

Main builds no such hill to cut. The roofs that answer are steep across the edge (a slope of 0.06 and up), where the
part that is cut off is a sliver within the band.

## The cure to try

Give the crossing to one of the edge's two ends, by a rule that reads alike from both: the change of side is the edge's,
and the vertex that takes it has the null edge. The section then passes the end, which is within the band of the plane.
A reader that only looks round one vertex cannot do it, so the two ends are read together. The pierce
(`boolean::vtxfac`) holds edges by the same rule. **Not read** whether it loses a crossing so.

## Done when

- The two documents answer under both normals at the three ε, with volumes that sum and the right one cut off.
- The two draws are made again against the main of that day, with none lost and none wrong.
- A box over one of them has its members' whole records, or stays open.
- The pierce is asked the same, and what it does is written here.
