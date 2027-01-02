---
id: how-close-an-offset-comes-at-its-stations-has-no-measure
kind: issue
title: An edge with no exact cover is read at 17 points from inside, and nothing says how close that comes on an ordinary part
status: open
opened: 2026-12-26
priority: P3
cost: E
---


`edge_support_below` (`crates/topo/src/cover.rs`) bounds how far an edge
with no exact cover reaches, from inside, by its vertices and by points at
the ends of `SUPPORT_PIECES` equal pieces of its parameter, 16 of them.
How far short of the edge's own extreme that falls decides how often
`GeomPred::Offset` refuses, and it goes with the square of the spacing.

The 16 was chosen and not measured, and no test goes red if an ordinary
part comes to refuse more. The one test of such edges
(`a_loose_end_lies_between_its_bounds`, `crates/topo/src/plane_offsets.rs`)
holds the bounds to be bounds, whatever the gap.

## Owed

The gap on a few ordinary edges (a cross-drilled rod, a ring with a corner
off, a loft's seam) as the share of an edge's length, and a test that holds
it there, or the exact extremes of
`work/refs/an-offset-of-a-spline-or-a-torus-section-is-bounded-loosely.md`,
which would leave the count nothing to decide on those edges.
