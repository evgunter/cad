---
id: a-revolves-wall-classes-are-held-in-a-vec-parallel-to-its-swept-segments
kind: issue
title: A revolve's wall classes are held in a Vec parallel to its swept segments, matched by index, with an OnAxis arm read as unreachable
status: open
opened: 2026-12-06
---


Found by BOXFINISH's constructed-loop sweep (two parallel collections
indexed alike where an entry of one must match the class of the same
entry of the other), the class `profile`'s constructed loop and the
loft's `Piece` were fixed for on the same branch.

`sweep::revolve::axis::LoopClasses` ("One loop's classification,
parallel to its swept segments") holds `walls: Vec<WallClass<T>>`
beside the swept segments it was read off, which live in another
`Vec<SweptSeg<T>>`: `revolve::runs::Collapsed { segs, cls, .. }` and
`revolve::full::Wire { segs, walls, verts, .. }` (built by `Wire::of`
from `col.segs[at(i)]` and `col.cls.walls[at(i)]`, the same index into
two vectors). Wall `j` is the class of segment `j`, and nothing but the
index holds them together.

The reader shows the cost: `revolve::full` (the wire's wall loop, near
`let surface = match walls[i]`) matches `WallClass::OnAxis =>
FaceSurface::Inherit` with the comment "Unreachable: wire segments are
off-axis by construction" — a silent arm standing for an invariant two
parallel vectors cannot state, where `[failure.taxonomy]` row 0 asks
for a type or a loud bug check. A wire segment carrying its class (one
`Vec` of segment-with-class, or a wire type whose segments are walls
by type) would make the arm unwritable.

Not fixed on the finding branch: outside its fence (the revolve's
classification, lathe's ground).
