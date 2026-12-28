---
id: a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations
kind: issue
title: A pair whose corner meets a point where the other's face touches itself refuses four of its six operations
status: closed
opened: 2026-12-27
closed: 2026-12-28
pr: 11904
priority: P1
cost: H
branch: boxfinish/the-arcs-of-a-face-at-a-point
---

The pose is that of
[the substitution row that names a face not met](a-substitution-row-names-a-kept-face-the-dropped-one-does-not-meet.md):
one body `a` has a face whose own edge runs through one of its corners' points,
and the other, `b`, has a corner at that point.

**Measured** on main at 9a91e0df635, 45 drawn poses, all boxes and wedges on a
quarter grid:

| Operation | What it does |
|---|---|
| `a ∪ b` | builds the right body, and loses its names (the row above) |
| `a ∩ b`, `a − b`, `b ∪ a` | `Join(UnpairedLooseEnds { count: 2 })`, all 45 |
| `b ∩ a` | `ClassificationInvariant`, all 45: in 39, "the side of a fate edge the kept face holds lies in no piece of the dropped face" |
| `b − a` | builds in 38, empty in 7 |

In the family `chain`, 31 of the 206 operations with such a face in an operand
refuse (15 %), and 371 of the other 9,694 (4 %).

## The trace

Main at 9a91e0df635, with a trial patch, thrown away. The least document: `a`
is the box x 1–1.25, y 1–1.5, z 0.75–1, with the wedge x 1–1.25 over (y, z)
(0.75, 0.5), (1.25, 0.5), (1.25, 0.75) and the wedge x 0.75–1 over (0.25, 0),
(1.5, 0), (1.5, 1), united in that order. `b` is the box x 0.75–1, y 1.25–1.5,
z 0.75–1. The point is P = (1, 1.25, 0.75).

**`a` has two vertices at P**: the corner of its face in x = 1 (297° there), and
one that the reduction puts on that same face's edge where it passes P (180°).
The face is what both corners hold: 117°, in two parts. Each vertex is paired with `b`'s
corner and read by itself.

**The false belief, one in every reader: a face holds about a point what its
corner at one vertex spans.** `b`'s face in x = 1 lies wholly inside `a`'s
material at P, over a part of the 297° that is no face:

| Reader | What it reads | What comes of it |
|---|---|---|
| `recl::recl_sectors` | `b`'s sector coincident with the 297° corner, so Eq. 15.3 lumps it | `a ∩ b`, `a − b`, `b ∪ a`: 2 crossings at P where none is, so `UnpairedLooseEnds { count: 2 }` |
| the same, its fates | `a`'s face dropped or kept under `b`'s sector | `b ∩ a`: `ClassificationInvariant` at the fate cut. `a ∪ b`: the lost names |
| `sectors::pair_search` | a crossing along a direction where the face is not (elsewhere in the draw, seed 212) | two pairs cross where one does |
| `vtxfac::cone_classes` | `b`'s edge `On` where it is `In` | 138 edges of 6,142 at a vertex with several partners, and none of 240,333 at a vertex with one (sampled against the solid, 1,200 seeds) |

`b − a` builds rightly on the least document only because the lump's false code
folds as the true one does.

**No operation builds a wrong body.** 3,782 drawn documents, 194 of them with
such a face, all six operations, each volume held against an exact one: none
wrong. `b − a` is empty in 24 of the 194, and empty is right in each.

**The trial**: a coincident pair asks the whole solid whether it lies there, and
where it does not, takes that side and writes no fate. Right answers of the 194:

| | `a ∪ b` | `b ∪ a` | `a ∩ b` | `b ∩ a` | `a − b` | `b − a` |
|---|---|---|---|---|---|---|
| main | 141 (84 without names) | 39 | 43 | 47 | 36 | 147 |
| trial | 141 (all named) | 124 | 124 | 130 | 36 | 143 |

The 3,588 documents without such a face answer as before, to the byte. In
`a − b` the refusal moves on to `LineWedges`, `Overlap`: the right result has
four sheets on a line there, which is
[a row of its own](../cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md).
Four documents lose three empty answers that main had by luck: the trial mends
the coincident pairs alone, and not the crossing ones.

**What is left after the trial**, 71 of the 194:

- 37 read as the same belief in records that are not coincidences (seeds 212
  and 1 traced, the others taken by their refusal). 6 more refuse
  `VertexReadTwice`: `b`'s vertex pierces the passing face, and is paired with
  the corner.
- 16 refuse `Escalated` on a straight corner in all six operations, and 12 are
  `JoinDesync`, `UnpairedLooseEnds` or single cases. Not traced. In seed 925
  nothing crosses at the self-touch, so its cause is elsewhere.

## The design

A site belongs to the point, and holds what the *solid* is there. A face's
part of it is a set of arcs between real edges: from each ray by which the
face's boundary leaves the point, counterclockwise to the first ray by which
any of its edges comes back, at whichever vertex. Here that gives the two arcs
of 27° and 90°, and the corner of 297° is asked by nobody.

The design is decided: `probe/briefs/design/what-a-point-holds-decision.md` on
`boxfinish/briefs` at 606c565d19e, with the two designers' reports beside it.

This row is its steps 1 and 2: the arc, the table by which two arcs meet, and
those arcs in `recl`, `cone_classes` and `pair_search`. The rest has rows:
[corners that the kernel cuts](../pointlink/a-corner-is-divided-by-a-direction-that-the-kernel-draws.md),
[a run between two vertices](../pointlink/a-run-between-two-vertices-at-one-point-is-refused.md),
[the check at rest](../pointlink/the-check-at-rest-cuts-a-point-by-directions-of-its-own.md),
[the record](../pointlink/what-two-solids-share-at-a-point-is-recorded-sign-by-sign.md).

## The pair search and its fates read by arcs (2026-12-27)

`boolean::pinch` holds a pair's crossings, its coincidences and the cuts that
the coincidences owe to the arcs. Right answers of the 194, against main at the
branch's base:

| | `a ∪ b` | `b ∪ a` | `a ∩ b` | `b ∩ a` | `a − b` | `b − a` |
|---|---|---|---|---|---|---|
| before | 142 (84 without names) | 39 | 43 | 47 | 36 | 147 |
| after | 164, all named | 145 | 145 | 164 | 36 | 164 |

Nothing that was right is lost, no volume is wrong, and the 3,588 others answer
the same to the byte. What still refuses:

- 88 `a − b`: [four sheets on a line](../cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md);
- 21 `a − b`, and 19 documents in three operations each:
  [a run between two vertices](../pointlink/a-run-between-two-vertices-at-one-point-is-refused.md);
- 30 in all six: [not traced](../pointlink/some-operations-at-a-self-touching-face-refuse-for-causes-not-traced.md).

The counts can be taken again from the branch `probe/self-touching-faces`
(`probe/self-touch/README.md`: family `six`, seeds 0 to 4000).

## Closed (2026-12-28): an edge's class is read by arcs too

`vtxfac::cone_classes` gathers the other operand's corners as its faces hold
them. Every edge classed over five families of drawn documents, against where the
other solid holds a point just along it, in all six operations:

| Family | Documents | Wrong before | Of those, inside read `Out` | Outside read `In` | After |
|---|---|---|---|---|---|
| boxes and wedges (`six`) | 3,782 | 492 | 0 | 0 | 0 |
| a slanted prism (`cone`) | 300 | 1,393 | 866 | 158 | 0 |
| two of them (`pair`) | 300 | 1,697 | 900 | 67 | 0 |
| both solids touch themselves (`twice`) | 300 | 928 | 0 | 0 | 0 |
| the same, turned (`spin`) | 300 | 1,289 | 1,145 | 4 | 0 |

The rest of the wrong ones read `On` where the edge is inside. A name asks only
whether the class is `Out`, so those moved none; the others did. An edge of
`cone` 2 was named `Outside` the face it crosses in `a ∩ b`, and `Inside` it in
`b ∩ a`. The row is
`emit_crossing_sense_at_a_self_touch::an_edge_through_a_faces_self_touch_is_named_as_it_crosses_in_either_order`
(`editor-core`).

No operation that built is lost. In `spin` 5 more build, which refused
`VertexReadTwice`.

**Beside a round partner**, main had six right answers that rested on a wrong
class. A ball's seam leaves the point along the partner's own edge (family `rod`,
seeds 797, 951 and 1369). The face's corner at the other vertex spans that ray and
does not hold it, so main read the seam `On` where it is `In`, and that sufficed.
With the corner cut, the seam runs along a ray that two faces share, and parts from
both only by its bend. The cone had both sides and could not place the crossing. It
does now (`link::Cone::crossing_at_a_shared_ray`): on a ray that just two faces
share, the side of the other face says on which side of the ray the crossing is.

*Not yet*, each with its row: beside a face with a horn at the point an edge can
still be classed wrong
([row](../pointlink/an-edge-beside-a-face-with-a-horn-is-classed-by-its-whole-corners.md)),
and so can one that parts from a face only by its bend
([row](../pointlink/an-edge-that-parts-from-a-face-one-order-down-can-be-classed-on-it.md)).

What still refuses has its rows, above.
