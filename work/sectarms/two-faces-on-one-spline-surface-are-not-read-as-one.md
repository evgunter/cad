---
id: two-faces-on-one-spline-surface-are-not-read-as-one
kind: issue
title: Two faces on one spline surface are not read as one, so a loft cut in two can't be united and tier 3 passes an unmerged pair
status: open
opened: 2026-12-24
priority: P0
cost: H
---


Before PR 10428 the face-pair door had no description of a spline, so a pair
of spline faces read `PairUnread::OutsideInventory` and no two were ever
glued.

## Built

- The door reads two splines (`geom-brep/src/one_net.rs`,
  `boolean/carrier_pair/verdict.rs`, `spline_pair`): one, no one record, or
  undecided. The boolean's glue takes the first, so two lofts built apart
  that share a wall subtract and intersect.
- The class reading bounds a cell against a spline record by the nets' gap
  and the cell's certificate (`one_record.rs`, `spline_cells_hold`).
- An edge left between two faces of one spline record is held off the body
  until the merge's surgery is over, and most such edges are gone by then.
  One that is not refuses by its name, or is certified on the record
  (`crates/topo/README.md`, `[topo.one-record.withheld]`).
- **A loft cut by one plane, level or upright, unites again**, and one cut
  by a notch does not yet: the table is in
  `work/sectarms/a-loft-cut-in-two-does-not-unite-again.md` (*What unites
  now*).
- Tier 3 and the merge refuse two neighbours that the door leaves undecided
  (`merge_faces::pair_continues`), in band by the pair's own margin and else
  as a limit that names the two faces. No boolean brings a body there yet
  (`work/sectarms/an-undecided-net-pair-has-no-boolean-that-reaches-its-refusal.md`).

## Owed

1. **Nets that the reading does not compare yet**: a knot must be inserted,
   or a degree raised, or the weights differ by one common factor.
2. **A point inside every face.** Two faces whose boundary points do not
   part them are asked at a grid inside each
   (`spline_region::farthest_inside`). A face too narrow for the grid to
   land in has none, nor has one whose trim is not read (`Trim::of`: loops
   that wind a closed chart, or rows not stored). Such a pair refuses as
   undecided where its boundary lies on both surfaces.

## What else stops a cut loft from uniting

- An edge that bounds a glued face, which the crossing stage searches for
  crossings with the partner's surface (`SplineCrossingUnsettled`,
  `work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`, under 1). It stops
  two lofts built apart that share a wall too, where an edge of one runs
  inside the other's wall. Where none does, their union builds
  (`work/sectarms/two-lofts-side-by-side-refuse-an-edge-their-join-makes.md`).
- The interior-loop guard, on one half's wall against the other half's
  neighbouring wall, a pair on two surfaces. It stops the halves' difference
  and intersection (seen at `x = 0.1` on the square barrel of half widths 1,
  1.25 and 1, with PRs 10300 and 10351 merged in). PRs 10060 and 10298
  change that guard.
- Two walls of a degree-1 loft that lie in one plane, where neither net
  reaches over the other
  (`work/sectarms/a-lofts-flat-wall-is-stored-as-a-spline.md`).

**Met on an egg in two half-turn walls (SPLINEWALL, 2026-12-26, under 3).**
Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall: the two walls share their whole boundary. The body finishes at `f64`
built in memory; its own STEP export refuses at import
(`NeighbourNetsUndecided`), and at `Interval` it refuses at the finish
(`MergeUndecidedAtRest`).
