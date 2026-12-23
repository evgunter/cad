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

**The rule** is at `geom_brep::edge_line` and in
`crates/geom-brep/README.md` ("Edge descriptions"): an edge's line is held
once, and nobody redraws it from its two ends while it still holds the
edge.

## What is left

- **The readers.** `census.rs`'s `edge_geo`, `containment.rs`'s straight
  edge and `ruled_region.rs`'s read the held direction. Two are left
  (`arm-five-of-check-nine-and-a-cones-touch-read-a-straight-edge-on-its-vertices-chord`). An edge whose vertices stand off its line
  is still read on its chord
  (`a-straight-edge-whose-vertices-stand-off-its-line-is-read-on-its-chord`).
- **A section edge of two planes** is minted as the chord of its ends
  (`splitting/join.rs`, through `chord_join`'s `mef_chord`). Its
  direction is the two normals' cross, which is ill-conditioned where the
  planes are nearly parallel as the chord is on a short edge.
- **An edge beside a spline**, which can show no line to hold
  ([its row](a-straight-edge-beside-a-spline-is-redrawn-from-its-two-ends.md)).
