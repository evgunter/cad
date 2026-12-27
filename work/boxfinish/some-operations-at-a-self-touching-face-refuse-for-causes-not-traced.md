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
[a Boolean at a point where a face touches itself](a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md)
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

**Beside two edges that bend apart**, one of 126 drawn documents still builds
its union with a face unnamed: the other solid's edge leaves along the same ray
as the two (family `horn`, seed 51). Its other operations refuse
`SelfTouchUnread` for that ray.

**Done when** each of the four is traced, and is cured or has a row of its own.

**To take the counts again**: the branch `probe/self-touching-faces` holds the
drawn families and the comparison (`probe/self-touch/README.md`).
