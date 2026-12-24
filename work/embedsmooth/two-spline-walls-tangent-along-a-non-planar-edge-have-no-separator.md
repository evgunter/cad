---
id: two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator
kind: issue
title: Two spline walls tangent along a non-planar edge have no separator that reads a cell off the edge
status: open
opened: 2026-12-13
priority: P3
cost: H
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
- A plane chosen through the edge's control points (`spline_plane`, in
  `planes_through`), holding the edge only to the band (`Banded`). It
  reads a cell on the edge where `ψ`'s value along the face's side is
  within the band, and a cell off it by value or by rate. On an edge in
  no plane the side reads past the band and the plane certifies
  nothing there.
- No carrier arm. A spline face has no `implicit_of`.
- No second-order reading of a smooth edge. Tier 3 classes no smooth edge
  beside a spline face (`EdgeClass`: check 4 keeps no class from agreeing
  stations there, `a-spline-faces-smooth-edge-walk-carries-no-drift-bound`),
  so `seam_parted` never sees such an edge. An edge it classes an `End` is
  read by the quadric between the two walls
  (`crates/topo/src/injective/quadric.rs`), which parts two walls that bend
  to opposite sides of it. The quadric is not asked of a smooth edge.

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

**The next step is a witness**: a G1 spline–spline edge off any plane,
measured. Until one exists, which reading it needs is not known.

**The options a witness would choose between**, by what each reads:

1. **A value for the graph separator off the edge.** Today the graph
   signs only a cell whose zero is on the edge. With a value, which
   needs a bound on how far a point is from the graph surface, it would
   also sign the cell beside the edge that does not reach it: the cell
   the dome refused on. It would read any G1 edge where the two walls
   leave the graph surface to opposite sides.
2. **Tier 3 classes spline-beside edges, and the second-order arm gets a
   spline separator** (a local second-order fit with its own error
   bound, or a spline implicit). It would read a tangent edge by how the
   walls curve off each other, as PR 8900 reads an analytic seam,
   including a wedge-0 end, which no first-order separator parts.
3. **Two faces cut from one net across a knot are read as one chart.**
   The pair becomes that net's self pair, read by the chart's own
   injectivity. It covers only a split knot line, and the faces' common
   parent has to be recorded at import.

## A wedge-0 witness for option 2 (EMBEDSMOOTH lane `embedsmooth/wedge-zero`, 2026-12-13)

These are not this row's case: their seams are straight, so they lie in
a plane. They are a witness for option 2's half, though.

- `a_swept_cusp_is_legal_at_rest::a_cusp_loft_passes_with_its_nurbs_seam_unjudged`
  is a spline–spline wedge-0 at a straight seam. At the census door it
  refuses `Uncertified { Edge(9v1), SecondOrder }`.
- `…::a_loft_whose_sections_disagree_passes_with_the_seam_unjudged`
  refuses `Edge(6v1)`, a wedge-0 at one end.

The plane through the seam exists, but no first-order separator parts a
wedge-0, so options 1 and 3 do not reach it. The separator choice for a
wedge-0 is set out on
`the-second-order-arm-certifies-a-declared-wedge-0-edge`. Whatever is
chosen there for the spline separator, and for tier 3's classing of
spline-beside edges, should be chosen once for both rows.
