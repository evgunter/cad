---
id: no-check-reads-whether-a-spline-faces-loop-crosses-itself
kind: issue
title: No check reads whether a spline face's loop crosses itself, and the measure answers
status: open
priority: P1
opened: 2026-12-24
---

## Seen (SECTARMS, PR 10291, 2026-12-24)

A spline face whose one loop crosses itself, or whose ring does, passes
every check there is and is given a volume and an area.

On a body: the block `[0.4, 1.6]² × [0, 1]` with its top a spline face,
and a face planted in the top over the closed walk (0.7, 0.6), (0.7, 1.1),
(1.2, 1.1), (1.2, 0.8), (0.5, 0.8), (0.5, 0.6), which crosses itself at
(0.7, 0.8). `topo::validate_geometric` answers `Ok(())` at ε = 1e-6, 1e-9
and 1e-12, and the measure answers a volume of 1.44 and an area of 7.68:
Green's sum counts the walk's two lobes with opposite signs, so each of the
two faces has a wrong area and the errors cancel in the body's. (The other
way round the walk, check 6 reads the ring's role inverted.)

The proof that a face's loops bound one region
(`crates/topo/src/spline_trim/loops.rs`, `loops_bound_a_region`) reads each
loop against every other and each loop's way round, not a loop against
itself. Its reader is the volume lane, for faces with rings; a face of one
loop is measured without it.

No verb is known to build such a loop. The planar half is
`tier3-never-checks-a-planar-loop-is-simple` (PR 9602), whose residue names
spline loops.

**The doors, run (SECTARMS, 2026-12-24).** `topo::finish` takes a body
whose pocket mouth crosses itself in a plane, and answers a volume for it;
its caller has to reach the Euler operators, which the façade withholds.
The STEP import refuses every such file that was tried, because its census
reads each pair of edges in space: `UnrecordedContact`, an
`EdgeEdgeCross` at the crossing. Tried at ε = 1e-6, 1e-9 and 1e-12: a prism
whose outline crosses itself, its top a plane, and the same with its top
the curved sheet `y = 0.5 + 0.1·x·z` as a `B_SPLINE_SURFACE_WITH_KNOTS`
trimmed by its own straight lines, whose uncrossed twin imports with its
volume. Not tried: a trim whose edges are splines.

## Owed

A typed refusal, in tier 3, of a spline face's loop that meets itself off
its shared vertices. `LoopsApart` reads two trees of pieces clear of each
other; a loop against itself is the same walk with each pair of neighbours
read at the corner they share.

- The block above is the row, for a ring and for the outer loop.

## What check 6 reads of it now (2026-12-24)

`topo::spline_trim::side` reads the side at a clear point, and before it
takes one it asks what the loops wind round at the other clear points **of
the same level of its search**. One that they wind round otherwise ends the
reading as `ChartSideUnread::NoOneRegion` (`side_rows`'
`loops_that_cross_read_no_side`, `one_edge_that_crosses_itself_reads_no_side`
and `a_bodys_loop_that_crosses_itself_reads_no_side`). **Check 6 refuses such
a face** (2026-12-25), as a defect: `ValidationError::SplineSideUnread` with
`SplineSideWhy::NoOneRegion`, whichever way its bit says
(`check_6_refuses_a_side_that_it_does_not_read`).

The first level is all that most faces are asked. Its points stand beside
the middle of each edge, or beside four places of a loop of one edge, on
either side, half way to the rest of the loops. The loops of a face share
256 such places.

**It is evidence and no certificate**, so this row stands. Not seen:

- **a narrow lobe.** Its point is half way into it, so a lobe under some 4ε
  wide has no clear one: a figure of eight whose second lobe is a square 4ε
  across reads the side of the first;
- **a lobe that holds none of the points**, being beside no place looked
  from;
- **two lobes that wind alike** (a loop run through itself the same way
  round), but where they overlap, by a winding of 2.
