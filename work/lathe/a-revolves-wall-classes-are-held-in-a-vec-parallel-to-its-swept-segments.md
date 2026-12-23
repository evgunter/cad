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

**Siblings in the same structs and one beside them (PR 8472's review,
2026-12-06).** The row above named `walls` only. Held the same way, by
index beside the swept segments they describe:

- `LoopClasses.verts` (`revolve::axis`): per swept vertex `j`, the
  class of segment `j`'s start, beside `walls` and the segments.
- `revolve::full::Wire { points, canon_verts }`: built by `Wire::of`
  from `col.segs[at(i)].a` and `.canonical_vertex`, the same index into
  the same segments again — two more copies of fields the segments
  already hold, at `k + 1` entries against the segments' `k`.
- `revolve::partial` (the loop-swept upgrade pass, near `match
  walls_all[li][j]`): a wall slot of `None` is read as an on-axis
  segment, held by `debug_assert!(matches!(col.cls.walls[j],
  WallClass::OnAxis))` — the pairing of a `Vec<Option<FaceKey>>` with
  `cls.walls` checked in debug only.
- `sweep::swept::joins(segs, pair: &[bool])`: the cosurface verdicts
  `pair` are built apart from the segments (`cosurface_pairs`) and read
  beside them; "A cosurface pair never mixes kinds, so the loop is all
  lines or all arcs" is a comment, and the all-lines case is an
  `unreachable!` reading `segs[0]` alone. A verdict carried with the
  join it decides (a join value per adjacent pair) would hold the kind
  agreement where the comment states it.
