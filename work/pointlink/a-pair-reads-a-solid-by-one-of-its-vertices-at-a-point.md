---
id: a-pair-reads-a-solid-by-one-of-its-vertices-at-a-point
kind: issue
title: A vertex pair reads a solid by one of its vertices at a point, and not by all that stand there
status: open
opened: 2027-01-02
priority: P1
cost: H
refs: [a-corner-is-divided-by-a-direction-that-the-kernel-draws]
---

A solid may have several vertices at one point: an edge of it that ends inside
or on the edge of one of its own faces has one, and the face's corner there is
another. The decision on what a point holds (item 1 of
`probe/briefs/design/what-a-point-holds-decision.md` on `boxfinish/briefs`, at
606c565d19e) is that the solid's link is held once for the point. The reduction
pairs each such vertex with the other solid's by itself. So `recl::recl_edges`
reads the material about a line from the sectors of one vertex, and the faces
of the other are missing from it.

**What it reads wrongly**, by run. `a` is a box on a wedge whose top edge runs
along the inside of the box's bottom, and ends with the box at x = 5; `b` is a
prism with an edge on the same line, in the box. At the line's end `a` has the
wedge's vertex and the box's. The wedge's pair reads `b`'s two faces outside
`a`, and both are inside it. Where the line's other end has one vertex, it reads
them inside.

**What becomes of it.** `touch_rows` (`crates/topo/src/boolean/mod.rs`) takes a
touch of two edges where either end reads it, since it cannot tell which end has
the whole. So a true touch is always on record, and a false one can be: the carry
drops it with the edge that goes, and the finish refuses it where both edges stay
(`the_gate_confirms_every_record::a_touch_of_two_solids_whose_materials_overlap_refuses`).

Of 7,200 drawn operations
(`a-solid-along-a-line-that-a-face-holds-refuses-at-most-poses`) the two ends part in
125. In 78 no two edges of the result are on the line, and in 41 each two that are
have a record: all 119 build and are right. The other 6, all `a − b` with a wall of `a`
at an end, refuse `EdgeInFace`, `Unplaced`: they build and are right with the row
left out.

**What to do**: read a solid's faces about a line from every vertex that it has
at the point, once the point's vertices are gathered
(`pair-stars-join-a-points-vertices-by-chains-of-pairs`). The two ends then give one
answer, `touch_rows` asks for that, and the 6 build.
