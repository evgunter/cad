---
id: the-line-and-curve-quadrants-lean-is-decided-in-chart-units
kind: issue
title: present_vertex_corner decides its second axis's lean in chart units at the line's chart direction, so on a cylinder the corner row's band reads radians where it reads metres elsewhere
status: closed
opened: 2026-12-03
closed: 2026-12-24
priority: P2
cost: E
---


## Finding

Found by EMBEDCHART's node-corner fix pass (PR 8052), sweeping the
module for decisions at `SELF_INTERSECTION_CORNER` once the two-curve
corner was given one scaling (`curves_lean`: the sine between the two
tangents in the surface's metric at the vertex, times the shorter
chord, in metres).

The corner row is documented as metres (`SELF_INTERSECTION_CORNER`'s
doc in `crates/topo/src/injective.rs`), and the plane corner reads it
so: `present_plane`'s `ray_inside` is a sine times the edge's own
length, its `lean(n1, bv)` a chart length on a plane's chart, which is
metres. `present_vertex_corner` (line and curve at a vertex alone)
decides `lean = n·B/|n|`, with `n` the line's chart direction turned a
quarter and `B` built as unit-metric directions times `len`, the
metric length of the line's *chart direction* `a`
(`straight`'s first value, a unit coordinate step on a cylinder). On a
cylinder of radius `r` whose line is a ruling (`a = (0, ±1)`), `n` is
along `u` and `lean` is `B`'s `u` component: radians, not metres. The
band then reads a different angle on a thin cylinder than on a fat one
(by the factor `r`), and on a plane chart a different one again (`len`
is the unit chart step's length there too, not the line's length).

It is a decision's scale, not its sign, so it moves which corners are
read within the band, never a certificate's soundness: the sector is
still decided, and `present_quadrant` reads every leg into `Q`
whatever `B` is.

Fix: decide the line corner's lean as the two-curve corner does, the
metric sine from the line's direction to `B` (or to the curve's
tangent) times the shorter of the line's length and the curve's chord,
so one scaling of one angle reads the band at every corner. Untouched by
the fix pass because it is main's corner and moves verdicts within the
band that the pass did not measure.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: a scale finding with no failing case.

## Closed (2026-12-24, tracker clean-up): fixed

`present_vertex_corner` (`crates/topo/src/injective.rs`) normalises both directions by the chart's metric at the vertex (`length`, from the surface's jet), and its comment says that the lean is an angle on the surface and not in the chart's units.
