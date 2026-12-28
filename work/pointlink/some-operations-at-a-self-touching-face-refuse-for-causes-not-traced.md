---
id: some-operations-at-a-self-touching-face-refuse-for-causes-not-traced
kind: issue
title: At a face that touches itself, 30 of 194 drawn documents still refuse most operations, for causes that are not traced
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Left over from
[a Boolean at a point where a face touches itself](../boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md)
once a face is read there by its arcs. Of 194 drawn documents (boxes and wedges
on a quarter grid; `a` is three united, `b` a fourth), these refuse in all six
operations:

| Documents | Refusal | Known of it |
|---|---|---|
| 16 | `Escalated`, whether a corner is straight | nothing; seed 376 |
| 6 | `VertexReadTwice`, or `PartnerAlongFace`: a vertex of `b` pierces one face of `a` and is paired with a vertex of `a` that stands on it | the point is inside that face, so it is held there a third way beside a corner and an edge; seeds 586, 425 |
| 5 | `JoinDesync` and `UnpairedLooseEnds` | nothing; seeds 766, 726 |
| 3 | `UnpairedLooseEnds`, `RingHomingAmbiguous` | nothing crosses at the self-touch, so the cause is elsewhere; seed 925 |

No operation builds a wrong volume in any of them.

**Two solids that both touch themselves at one point, and one of two pieces.**
Of 2,635 operations that main refuses `NonManifoldResult` on 900 drawn
documents (families `pair`, `twice` and `spin`, 300 seeds each), 214 build and
are right, 199 build and are refused at rest (`ResultInvalid`), 78 refuse
`LineWedges`, 66 `SharedVertexCrossings`, 69 `NonManifoldResult` still, 19
`EdgeInFace`, 12 `JoinDesync`, and 1 an invariant of the fates; the other 1,977
are runs between two vertices. The 199 are not traced: main's refusal
said that no body holds the result, and at least the 214 show that it said so
of too many.

**Beside two edges that bend apart** a union can still lose a name, where the
other solid's edge leaves along the same ray as the two. Of 1,100 documents drawn
there, 7 do (family `horn`, seeds 51 and 568; `along`, seeds 306, 735, 857, 960
and 1394). Their other operations refuse `SelfTouchUnread` for that ray, but for
`b − a`, which is right. The rows
`a_boolean_where_a_face_touches_itself::what_meets_a_horns_own_ray_…` hold two of
them as they are.

*The cause*, traced on seed 51. The face is a horn there between the two edges,
and the corner that starts it spans 225°. `b`'s top, coplanar, spans 0° to 180°
of those. `link::arc::common`, asked from the horn's own ray, takes the horn for
the whole corner, so `b`'s top is read as lying on the face
(`Pinches::overlap`). The coincidence is lumped, the crossing along the horn's
ray goes with it, and the fate names a direction at 45° that the face does not
hold. `b`'s edge bends more than either of the horn's, so in truth the two share
nothing.

*What a cure takes.* To refuse wherever a kept piece would be named at a horn was
tried: 43 answers in the 1,100 documents that are right on main then refuse. That
a horn holds no direction is not enough either, by reading: the crossing would
then stay, and refuse `b − a` as well, which is right. `b`'s edge has to be read
against the horn's two by their bends, for the overlap and for the crossing.
`link::tied` orders two edges so, and `Pinches::runs_inside` reads a kept edge by
it already.

**To take the counts again**: the branch `probe/self-touching-faces` holds the
drawn families and the comparison (`probe/self-touch/README.md`).

**Lumps of triangles that touch at corners** (review of PR 11960): of its lumps, drawn as triangles of a random
triangulation and united one by one, about a quarter to a half refuse `SharedVertexCrossings` in the lump's own union,
where three or more parts meet at one point. The generator is `tri` in the review's probes. The closed
`work/cleavetail/three-corners-alternating-round-a-corner-refuse-at-the-join.md` cured one pose of that refusal. None of
these is traced.
