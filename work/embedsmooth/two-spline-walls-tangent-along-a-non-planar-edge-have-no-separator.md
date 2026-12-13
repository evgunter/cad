---
id: two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator
kind: issue
title: Two spline walls tangent along a non-planar edge have no separator that reads a cell off the edge
status: open
opened: 2026-12-13
priority: P3
cost: H
design: true
---


## Finding

Found while closing
`two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`
(2026-12-13, branch `embedsmooth/spline-seam`). No fixture reaches it.

**What is read today.** Two spline walls that meet tangent (G1) along a
shared spline edge are read by these separators:

- The shared edge's graph (`graphs_of`). It signs a cell whose zero is
  on the edge, by the rate across it. It has no value off its zero
  (`Psi::value` is `None` for `Psi::Graph`), so it cannot sign a cell
  near the edge that does not reach it.
- Where the edge lies in one plane, that plane (`spline_plane`, in
  `planes_through`). It reads every cell, by value or by rate.
- No carrier arm. A spline face has no `implicit_of`.
- No second-order arm. Tier 3 classes no edge beside a spline face
  (`EdgeClass`: check 4 exempts it by kind), so `seam_parted` and the
  `End` arm never see such an edge.

**Where the dome stopped.** Measured on the dome before the plane
landed: every edge-sharing pair spent its splits beside the pole. There,
cells of one quarter that are off the meridian lie within about 1e-8 m
of it. The graph reads none of them, and each pair refused at the
depth floor.

**What is not read.** A G1 edge between two spline walls that lies in
no plane has only the graph. Examples are a knot line of a net that is
not a meridian, or two lofted walls cut along a space curve. Wherever
its cells come within the walk's floor of the edge without touching it,
such a pair is expected to refuse the same way. This is not measured:
there is no witness.

**The options.** Each one needs a design decision before it is built:

1. A value for the graph separator off its zero. It is the edge's
   projection's inverse, so it needs its own bound.
2. Tier 3 classes spline-beside edges (`Seam`), and the second-order
   arm gets a spline separator. That is a local second-order fit with
   its own error bound, or a spline implicit.
3. Two faces cut from one net across a knot are read as one chart's
   self pair. Only the knot-line case is covered, and the faces' common
   parent has to be recorded.

A witness should come first: a G1 spline-spline edge off any plane.
