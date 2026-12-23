---
id: a-straight-edges-line-is-redrawn-from-its-two-ends-each-time-it-is-described
kind: issue
title: A straight edge's line is redrawn from its two ends each time the edge is described or joined, so over a box its direction is the box's width over its length
status: open
opened: 2026-12-23
priority: P1
cost: H
---

Found tracing `kitchen_sink#v18` at `± 1e-4` with the box-scalar leaf
switch deleted: main certifies it, and the deletion refuses it.

**What is there.** An edge described again keeps a curve's certified
carrier but drew a line anew as the chord between its two vertices
(`geom_brep::IntersectionDraft::of`), and every boolean, merge and split
describes its edges through it. A planar join drew the joined line the
same way (`edge_join::join_one`).

**What it costs.** A chord's direction is worth its ends' width over its
length. In that document an edge along x, 1.5 ± 5e-5 long, holds
`[0.99993, 1.00007]` for its first component, and a vertical edge at that
x, whose foot and top read the box apart, a slant of `± 8e-5`. At every
member both are exact. The census then reads the direction undecided
against an arc that ends at the edge's corner. At `f64` it is rounding:
an edge a millimetre long 500 m out turns by `3e-11` at each description,
where the line it held was exact.

**The rule.** An edge's line is held once, and nobody redraws it from its
two ends while it still holds the edge: its ends within half the band's
zero of the line, and the line there within half of it of both surfaces.
An edge described again keeps such a line; a joined edge takes the line
of whichever piece's holds it, the kept one's first. Past that slack the
line is redrawn. A line run on over a longer span can miss the far
vertex, and one set against another record of its surface can stand past
the band's zero where the chord cannot.

## What is left

- **The readers** are done: `census.rs`'s `edge_geo` and the straight
  edge of `containment.rs` read the held direction
  (`geom_brep::line_through`). An edge whose vertices stand off its line
  is still read on its chord
  (`a-straight-edge-whose-vertices-stand-off-its-line-is-read-on-its-chord`).
- **A section edge of two planes** is minted as the chord of its ends
  (`splitting/join.rs`, through `chord_join`'s `mef_chord`). Its
  direction is the two normals' cross, which is ill-conditioned where the
  planes are nearly parallel as the chord is on a short edge.
