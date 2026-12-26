---
id: a-section-ring-of-several-arcs-or-through-a-crease-is-listed-open
kind: issue
title: A section that goes round a closed spline wall is listed open where the seam is creased, is crossed more than once, or the partner is a spline
status: open
opened: 2026-12-26
priority: P2
---

## What

A plane's section that goes once round a closed spline wall is closed where
it is made (`crates/geom-brep/src/ssi/ends.rs`, `Ends::rings`): one branch,
from the wall's side to its other side, that is refitted as a loop. The other
branches that end at the seam are still listed as arcs with two ends there
(`BranchEnd::Rim`), and a cut that needs them joined refuses, typed
(`WallSectionFault::Unpaired`, `UnpairedLooseEnds`):

- **A wall creased at its seam.** No periodic cubic, which is smooth, goes
  through the crease, so the arc is certified as it was marched. Such a wall
  usually has an edge there, but two faces may leave the seam inside one.
- **A closed curve that crosses the seam more than once.** Each crossing ends
  a branch, so the curve is several arcs, and none of them goes round. A steep
  plane that cuts a disc out of the wall across its seam is the ordinary case:
  its loop is two arcs that meet twice at the seam.
  Driven: the 16-sided barrel, one face, split by `x = 1.08`, refuses
  `PadsMeet` with a gap of zero, the two arcs' tubes meeting where they do.
- **A partner that is a spline.** The pair's reading
  (`crates/geom-brep/src/pair_section/spline_pair.rs`) makes no ring.

## Done when

Arcs that end at one point of a closed wall's seam are one component, or each
reader takes the seam's crossing as a place inside a component, for each of
the three; a steep plane across the seam cuts a wall, with its volume against
a second path.
