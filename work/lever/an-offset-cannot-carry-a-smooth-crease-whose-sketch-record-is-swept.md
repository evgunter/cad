---
id: an-offset-cannot-carry-a-smooth-crease-whose-sketch-record-is-swept
kind: issue
title: An offset of a cap refuses where a smooth crease up to it keeps a swept sketch record
status: open
opened: 2026-12-24
priority: P1
---

`topo::replace_face_offset` moves a cap along the edges that run up to
it. Where such an edge is smooth it rests on its two faces' pair
(`OnPair`) and keeps the record of how it was drawn, a sketch point swept
along the extrusion (`MappedSource::ExtrudedPoint`). The door restates
that record to end where the edge now ends, and
`move_mapped_endpoint` (`crates/topo/src/replace_face.rs`) can restate a
sketch LINE only. So it refuses `CarrierLaneUnsupported`, "it is drawn
from a sketch arc or sweep, which the offset cannot redraw", on an edge
that is a straight line.

The body, from a review of PR 10486, at ε = 1e-9: a strip 1e-3 wide and 3
high beside a unit wall, turned 500ε off it. Its cap moved by 0.5, 40 or
−0.5 refuses. The strip 1 wide moves, since its crease is a corner and
keeps no such record. Pinned by `a_cap_moved_up_a_smooth_crease_is_refused`
(`crates/topo/tests/a_doors_change_of_width_moves_an_edges_class.rs`).
On `oneround/ev-definite-sign` at `f6b5e79ea0`, with neither PR 10099
nor PR 10486, the narrow strip's cap moves too: the crease is a corner
there.

**It is not the cause of
`a-door-that-changes-a-faces-width-leaves-the-class-of-edges-it-never-touches-stale`**:
nothing is wider or narrower across the crease after this move, and its
class is right before and after. What is missing is the move of a swept
record's end. The point's trajectory cut at its new length is one, and
the door already restates a sketch line in the same place.

P1: a normal verb refuses a normal body that it moved before.
