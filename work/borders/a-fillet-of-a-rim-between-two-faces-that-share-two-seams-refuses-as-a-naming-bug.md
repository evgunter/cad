---
id: a-fillet-of-a-rim-between-two-faces-that-share-two-seams-refuses-as-a-naming-bug
kind: issue
title: A fillet or chamfer of a closed rim fails as a kernel bug where two seams of the wall lie between the same two faces
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## Witness

Scenes: a rod of radius 1 and height 2 (one full revolve, or an extruded circle)
cut into sectors about its axis by an intersect with a wedge each, the sectors
united in one union, then `Node.fillet` or `Node.chamfer` of 0.1 on every edge of
the top rim. Through Python, at `f64` and the default ε, in every member order.

Two halves (0 to 180 and 180 to 360 degrees) refuse in both orders, on main
`2fbbdaef7aa` and since PR 11252 alike:

> name emission found a kernel bug — an invariant it relies on does not hold: the
> crossing of the seam edge of (…) and (…) of Union … by the blend band over …

So does a half beside the other half cut in two by height, in all six orders. On
main three thirds, a half with two quarters, and four quarters do too, since its
wall came back in two pieces from any of them. Since PR 11252 those walls keep a
face for each piece, no two seams lie between the same two faces, and each of
them builds. A fillet of a rod that was cut in halves and put back is ordinary
work, and the message tells the user to report a kernel bug.

## Why

The band crosses each seam of the wall, and the crossing is named by the seam
and the band (`RoleSeg::BandCross` in
`crates/editor-core/src/names/emit_blend.rs`). It cites the seam by its line
(`edge_line` in `crates/editor-core/src/names/role.rs`), which is the name with
its piece qualifier, `Fragment(Ends)`, taken off. The united halves' two seams
lie between the same two faces, so their names are one seam's with two such
qualifiers (read off `Evaluation.all_edges`, and none is tied). Without them the
two crossings have one name, and the table refuses the second
(`NamingError::Duplicate`). The rod cut by height has the same: its half meets
each quarter along a seam with a corner in it.

## Done when

The halves' fillet and chamfer build with every crossing named, by the place
along the band where it stands, or tied as other cells are, and never refuse.
