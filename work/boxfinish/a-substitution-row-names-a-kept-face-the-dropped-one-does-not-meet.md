---
id: a-substitution-row-names-a-kept-face-the-dropped-one-does-not-meet
kind: issue
title: A substitution row names a kept face that the dropped one does not meet, and the union loses its names
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P1
cost: M
branch: boxfinish/a-substitution-names-a-face-it-meets
pr: 11877
---

**Found** by the lane on `which-operand-faces-a-booleans-face-holds-follows-how-the-operand-was-written`, in the drawn family `chain` (boxes and wedges on a quarter grid, united and cut in turn), seed 5223, step 10, a union, on main at f870f95e46.

The union builds, and its record says that operand B's face `4v1` is held by A's kept face `29v3` (`SubstitutedFace { operand: B, face: 4v1, by: 29v3 }`). The finished `29v3` is on x = 1, y 0 to 1.5, z 0 to 0.75, and does not meet `4v1` in area. So `Holdings::of_records` refuses `HeldRefusal::NotUnder { member_face: (1, 4v1) }`, and in a document the node fails `NamingError::HoldingsUnread`. The user loses the document, for a row.

Nothing was parted, so it is not the fault of that row, and it stands after its cure. 1 of 9,900 operations of `chain` 5000 to 5900, and none of `wlong` 0 to 2059.

**Not traced.** It may be kin to the 2 or 3 `substituted` rows that one body has under different orders of a join's segments (`arcplug/12`, `/20`, on `review/ring-goes-with-its-partner`), which was not run.

**Done when** the row names the kept face that meets the dropped one, or is not written, and the least document of the shape is a row.

## Traced (2026-12-27)

**It is so on main at 9a91e0df635**, with the same row. The least document
found, four pieces united in turn (lengths in m; a wedge is over its `(y, z)`
triangle):

| Piece | x | y | z |
|---|---|---|---|
| box | 1 to 1.25 | 1 to 1.5 | 0.75 to 1 |
| wedge | 1 to 1.25 | (0.75, 0.5), (1.25, 0.5), (1.25, 0.75) | |
| wedge | 0.75 to 1 | (0.25, 0), (1.5, 0), (1.5, 1) | |
| box | 0.75 to 1 | 1.25 to 1.5 | 0.75 to 1 |

**The kept face touches itself at a point.** After three pieces, the face on
x = 1 has a corner at (1.25, 0.75), where the first wedge's tip stands on the
underside of the box. The face's own top edge, z = 0.75, runs through that
point and has no vertex there. So the face holds less about the point than its
corner does: the corner opens over 297°, the strip above the edge among it.

**Where the row is written.** The last box has a corner at that point. The
vertex-vertex site (`recl::recl_sectors`) reads its sector, which is above the
edge, against that one corner of the kept face. No edge of the corner runs into
the sector, so it takes the corner to hold it wholly, and pushes a
`fate::FateCorner`. `fate::cut` then names the piece of the kept face there;
the face is one piece, so `sector_piece` answers with it and reads nothing. The
argument is "a face holds, about a vertex, what its corner there spans". It is
false where the face has another corner or edge at the same point. No order of a
join's segments and no choice by carrier comes into it.

**Who else rests on that argument.** By reading, not shown failing:
- `recl_sectors`' `FateEdge`: a kept edge that runs into the dropped sector is
  taken to have the kept face beside it, about that point.
- `vtxfac`'s `FateEdge`s, of a kept corner on a pierced face. Its `FateCorner`
  does not: `KeptAt::Pierced` reads where the point lies in the face.
- `FateCuts::is_substituted`, by which a face with such a row is in no discard
  row either: here the box's lost face is in none.

**How often.** `chain` 5000 to 5900 (9,900 operations): 206 have an operand with
such a face, and the one false row is among them. Of 18,000 unions from the least
document with its bounds moved by a quarter, 273 have one, and 121 of those
lose their names. No holding refused without such a face in either draw.

**The union that loses its names is the right body**: in the 45 poses looked
at, the volume is the one that each order of the pieces gives.

**Not kin.** `arcplug/12` and `/20` write 2 or 3 rows as the join's segments are
ordered, for the same two pairs of operand faces: one of the two is cut into two
pieces under some orders. No holding refuses there (24 orders each).

## Closed (2026-12-27)

The false row came of reading a face by its corner at one vertex, where the
face holds less. The pair search and its fates now read the face's arcs, so no
row is written over a part that is no face. The least document is the row
`a_boolean_where_a_face_touches_itself::a_corner_over_what_the_face_does_not_hold_neither_crosses_nor_coincides`,
which holds every face named. In `chain` 5000 to 5600 the one union that lost
its names (seed 5223) keeps them.

Beside a horn, two edges of the face that are tangent at the point, the face's
arcs did not read at first and the corners stood for it: 27 operations on
2,647 documents drawn beside arcs and slanted prisms lost their names on main, so
or as above. The two edges are now ordered by their bends, and the row is
`a_boolean_where_a_face_touches_itself::a_union_beside_a_horn_keeps_its_names`.
What is left is where the other solid's edge leaves by the horn's own ray
([its row](../pointlink/some-operations-at-a-self-touching-face-refuse-for-causes-not-traced.md)).
