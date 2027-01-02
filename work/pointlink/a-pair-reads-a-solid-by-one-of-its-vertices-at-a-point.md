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

**What becomes of it.**

- `touch_rows` (`crates/topo/src/boolean/mod.rs`) takes a touch of two edges only
  where both ends read it, since it cannot tell which end has the whole. So a
  true touch that one end misses has no row of its own.
- **Nothing behind it catches a true touch left out between two solids of the
  result.** The finish raises an unrecorded meeting inside one solid only
  (`the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`).
  By run, with every touch row left out on purpose: two unions refuse
  `ResultInvalid`, and the union of a box, a wedge with its edge on the box's bottom
  and a prism with an edge along the wedge's builds, at the right volume, with the two
  edges on one line for 1/16 and no record.
- With the rule as it is, none is known. Of 7,200 drawn operations 125 leave a touch
  out, and every body built has a record of each two edges on one line and of each edge
  inside a face
  (`a_boolean_where_a_face_touches_itself::a_solid_drawn_along_a_line_that_a_face_holds_builds_right_or_refuses`).
  No argument says that it holds beyond that family.
- Where both ends miss the same face they agree on a touch that is none. The
  carry drops it with the face that goes.

**What to do**: read a solid's faces about a line from every vertex that it has
at the point, once the point's vertices are gathered
(`pair-stars-join-a-points-vertices-by-chains-of-pairs`). `touch_rows` then asks
for one answer from the two ends again.
