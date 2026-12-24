---
id: two-faces-on-one-spline-surface-are-not-read-as-one
kind: issue
title: Two faces on one spline surface are not read as one, so a loft cut in two can't be united and tier 3 passes an unmerged pair
status: open
opened: 2026-12-24
priority: P0
cost: H
---


The face-pair door (`topo`, `carrier_pair_relation`) has no description of a
spline, so a pair of spline faces reads `PairUnread::OutsideInventory`.

- A union of a loft's two halves refuses in every pose tried, although the
  halves' walls hold the same net, bit for bit.
- The merge and tier 3 turn the unread pair into "do not merge"
  (`merge_faces::pair_continues`: `OutsideInventory => Ok(None)`), so a
  finished body can hold two adjacent faces of one spline surface, with
  nothing said.

Owed, by `crates/topo/README.md` ("What else tier 3 asks",
`[topo.one-record.token]`, C4):

1. The door's reading of two spline faces: one, none, undecided. Curves have
   it (`geom-brep/src/curve_pair/walk.rs`, `one_spline_over`).
2. The class reading's bound against a spline record: no moved cell is
   farther from the kept surface than the two surfaces are apart.
3. An edge between two faces of one spline record restated on that record.
4. Tier 3 and the merge refuse an undecided pair. Count how many bodies of
   the corpus are undecided first.
5. Nets that need a knot inserted or a degree raised to compare.

This alone does not make the union build. The cut loft meets other refusals
before and after this one, which PR 10300 lists and the lanes behind it take.
Two walls of a degree-1 loft that lie in one plane are the
other row, `a-lofts-flat-wall-is-stored-as-a-spline`: neither wall's net
reaches over the other wall.
