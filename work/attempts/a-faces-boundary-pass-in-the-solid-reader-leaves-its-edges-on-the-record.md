---
id: a-faces-boundary-pass-in-the-solid-reader-leaves-its-edges-on-the-record
kind: issue
title: A face's boundary pass in the point-in-solid reader leaves its edges on the record, so a leaf that passes the face over parts from its witness
status: open
opened: 2026-12-24
priority: P1
cost: M
---


`solid_contain::point_in_solid_faces` asks each face, before any ray, whether
the point lies on it: `SolidPointRead::OnPlane`, and on a face whose plane
holds the point the face's loop, edge by edge (`LoopRead::PolygonSegment`,
`PolygonBoundary`). Each is a verdict of the node. Where a box leaves an
edge's distance undecided, the loop's walk stops there and the pass goes on to
the next face, so the leaf's record is short of the edges its witness read. The
point's side is then answered (`SolidPointRead::Read`), and no escalation
stands on the leaf: it parts, which is final.

**Five of 352 documents drawn part so**, off `attempts/pair-walk`
(95f4a40c05) with the draw of its review (`review_10503_members.rs`; the
measure is in
`a-vertexs-edges-are-read-against-a-gathered-cone-step-by-step-on-the-record`):

| Document | Witness | Leaf |
|---|---|---|
| 1:106, 1:109 (intersections), 3:90 (a cut), 3:101 (a union) | `PolygonBoundary` Positive | the next edge's `PolygonSegment` |
| 3:78 (a union) | `OnPlane` Negative, the next face's | `PolygonSegment` Positive, an edge of this one |

No member sampled of any of the five builds another body than the witness.
In 3:78 the leaf leaves the point's elevation off one face undecided, and asks
whether its foot is in that face (`face_holds`' in-band arm), where the witness
reads it off the plane. In the other four the same face is read less far.

**The question is one**: whether the point is on the solid's boundary, inside
or outside. The rays after the pass are already behind the reader door, and
the pass's faces are not. What an undecided edge means for the answer is the
pass's to say (its ladder keeps it, ranked), and it is on no record of the
leaf that it was kept.

**Not checked**: which reading let the escalation of the undecided edge go.
It is not on the leaf's record, and that it is rightly superseded there wants
an argument before the pass goes behind the door.
