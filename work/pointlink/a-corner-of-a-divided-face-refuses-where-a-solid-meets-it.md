---
id: a-corner-of-a-divided-face-refuses-where-a-solid-meets-it
kind: issue
title: Where a plane's face comes to one vertex as two faces, a solid that meets it there can end as a kernel bug, or refuse at the corner of a horn
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
---

An operand with two faces of one plane that meet at one vertex (`touching` and
`beside_an_arc` of `crates/sweep/tests/a_boolean_where_a_face_touches_itself.rs`). Two
of the scenes there do not build at that vertex, each for a cause of its own. Neither is
new: of the six orders in which each operand's three members can be united, four gave
the two faces, and these refusals, before the booleans divided a face that its boundary
cuts apart (`boolean/cut_apart.rs`). The other two gave one face of two regions, on
which more of the operations built. All six give the two faces now.

**A wedge through the corner** (`touching(7.0, 2.0)`, and the wedge of
`a_wedge_across_the_vertex_of_two_faces_builds_two_operations_of_six`):

| operation | |
|---|---|
| `a ∪ b`, `b ∪ a` | `ClassificationInvariant`, "two edges touching along a line are read at other than their two ends" (`touch_rows`, `boolean/mod.rs`) |
| `a ∩ b`, `a − b` | `Join`, "mekr: loops … belong to different faces" (`NotSameFace`) |
| `b ∩ a`, `b − a` | right |

Both read to a user as a fault of the kernel's, and are.

**A corner beside a horn** (`a_corner_at_a_horns_vertex_refuses`, three scenes): all six refuse `Escalated`, "whether a corner is straight or
folds back on itself is undecided: margin 5e-1 … a decided sign this decision cannot
use". The face's corner there is a cusp: its two edges leave along one ray and bend
apart. The corner is decided to fold back, and the sector reading has no answer for
one whose edges are curved.

## The causes, by run

Taken on main at 4892f510347 with prints in the reduction, and with one change at a time
behind a switch. The two scenes share no cause. Lengths are in the quarters that
`touching` is written in.

**The wedge: what a face is to a line is read at one end and not at the other.** The
narrow wedge's top edge rests on the inside of the box's bottom face, along the line from
P = (4, 5, 3) to Q = (5, 5, 3), and an edge of `b` lies on the same line.

- At P, `a` has one vertex. The half-turn of the box's bottom face is divided there by a
  direction that the kernel draws, and it falls on the line. So `recl_edges` has a
  mention of the line from that face, folds the face into the wedge's material
  (`Folded`), and reads the truth: both flanks of `b`'s edge are in `a`.
- At Q, `a` has two vertices, the wedge's and the box's. The pair of the wedge's holds no
  face of the box, and reads `b`'s flanks out of `a`. That is the first wrong thing.

Two faults come of it:

1. *The unions.* Q reads a touch and P reads none, and `touch_rows` takes a touch that
   one end alone reads for a broken invariant. The comment at `recl_edges`' `meet` says
   that such a touch is not taken. With it left out, `a ∪ b` builds 683/2880, which is
   right, and `b ∪ a` goes on to the second fault.
2. *The join.* With the face folded in, `resolve_edge_edge` has a germ at P whose
   flanker of `b` is the bottom, which lies on the face that was folded in. At Q the
   same run is read by `resolve_edge_sector`, and is on `b`'s wall. The two null edges
   that the run joins are then on two sides of `b`'s edge, and `mekr` finds two faces.
   `edge_sector_crossing` has the rule: beside a flanker on the face, the crossing is
   the other flanker's. `resolve_edge_edge` asks `crossing_flank` alone. With that rule
   there too, `a ∩ b` and `a − b` build 37/2880 and 0.2137152778, which are right.

With both changes all six build with the right volumes. `b ∩ a` and `b − a` are right
without them, since the first operand's copy of the flush faces is kept and no run goes
along the line.

*The drawn direction decides it.* With the narrow wedge and `b` slanted by 1 in 2, so
that the line leaves P off the drawn direction, no face is folded at P, both ends read the
same touch, and all six build as the code is, with volumes that agree with each other.

**The horn: a cusp has no answer in the walk of a star.** `Star::walk` refuses at the
vertex of `a`, before any pair is read. The corner is the slab's top between the arc of
`through` and the other member's edge. `sector_shape` asks of the two tangents whether the
corner is straight or folds back, and takes no bends. It folds back, and the face is the
horn between the edges, of no width to first order. `link::tied`, given the same two
edges with their bends, answers `Tie::AtStart` in all three scenes.

- It needs no divided face. A prism on a lone cusp, which no boolean made, refuses the
  same in all six operations against a prism that stands on its tip.
- `topo::split` of the scene's `a` by a plane through the vertex refuses the same
  (`SliverSector`), at each of six slopes.
- With the walk asking `link::tied` at that refusal, and holding an `AtStart` corner as a
  sector with no direction inside it, all eighteen operations of the three scenes give
  the right volume (the common part taken by hand from the profiles; `b − a` is empty in
  the first two).
- That is not enough for a cusp at large. Where a prism on a lone cusp
  and another share a length of the upright edge there, the operations end in `LineMaterialUnread`, or, with `b` first, in
  `ClassificationInvariant` ("every sheet of a line cone abstains …"), and the second is
  given with or without the change. And `b − a` of the prism on the tip ends in "a fate
  cut's end is no contact of the dropped face".

Of the 124 rows of `sweep`'s `all` tests whose name has `boolean` in it and that run by
default, each of the three changes alone turns only the row that states that scene's
refusals. The rows of `topo` and the ignored ones were not run.

## By reading

- The wedge's is next to
  [the P0](a-corner-is-divided-by-a-direction-that-the-kernel-draws.md): with no drawn
  direction there is no mention of the line from inside a face, so P reads as it does in
  the slanted pose. If that row folds in a face whose inside holds the line, P is right at
  every slope and Q is not, so the first change above is needed at every slope.
- A reading of all of a solid's vertices at the point would make Q's reading true. The two
  changes do not need it: the box's own pair at Q records the run.
- The horn's is not the P0's. `Star::undivided` of PR 11970 (at 9077329c3e5) does not ask
  whether a corner folds back, and `sides_passed` has a horn pass no side. That serves the
  split. The Boolean still takes `Star::walk` there, for the pierce and for two vertices,
  so the draft changes neither scene.
- `Pinches` has no answer yet for a crossing or an overlap along a horn's ray
  (`boolean/pinch.rs`, *Not yet*).

## Done

When the six operations of each scene build with the volumes that the rows' comments
give, or refuse with a sentence that is not a kernel bug's.
