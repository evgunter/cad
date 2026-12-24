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

## Built

- The door reads two splines (`geom-brep/src/one_net.rs`,
  `boolean/carrier_pair/verdict.rs`, `spline_pair`): one, no one record, or
  undecided. The boolean's glue takes the first, so two lofts built apart
  that share a wall subtract and intersect.
- The class reading bounds a cell against a spline record by the nets' gap
  and the cell's certificate (`one_record.rs`, `spline_cells_hold`).

Still owed: 3, 4 and 5 below. An edge that bounds a glued face is still
searched for crossings with the partner's surface, so a shared wall with an
edge inside it refuses (`SplineCrossingUnsettled`): the branch
`sectarms/a-fitted-edge-lies-on-its-glued-face` reads it on the record, for
every kind of surface. The union of two lofts across a shared wall,
and of a cut loft's halves, stops at the wall's own spline edges
(`GermEdgeCarrierUnsupported`), which the row
`a-loft-cut-in-two-does-not-unite-again` of PR 10300 lists. The halves' own
difference and intersection stop at the interior-loop guard, on one half's
wall against the other half's neighbouring wall, a pair on two surfaces
(seen at `x = 0.1` on the square barrel of half widths 1, 1.25 and 1, with
PRs 10300 and 10351 merged in; PRs 10060 and 10298 change that guard).

## Owed

By `crates/topo/README.md` ("What else tier 3 asks",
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
