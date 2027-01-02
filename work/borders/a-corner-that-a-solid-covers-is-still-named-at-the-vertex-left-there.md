---
id: a-corner-that-a-solid-covers-is-still-named-at-the-vertex-left-there
kind: issue
title: A union still names a vertex for a member's corner that another member covers, or that stands at the vertex beside it
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What a user meets

Two wedges stand on z = 0, each rising from its tip at the origin to a height of 0.5
at 2.2 from it, 18 degrees wide, one along +x and one along -x. A square frame,
[-3, 3] squared less [-1.5, 1.5] squared, heights 0 to 1, joins their far ends, so
that the three floors are one face. A box is the fourth member. Both unions build in
all 24 orders of the members, with one table, and that table cites the second wedge's
corner at a vertex that is not it:

- **The box covers the second tip**, [-0.9, 0] by [-0.5, 0.5] by [-0.4, 0.4]. One
  vertex is left at the origin, the first wedge's tip on the box's side. It is named
  `Merged` of both wedges' corners.
- **The box lies under the second wedge**, [-0.9, 0] by [-0.5, 0.5] by [-0.4, 0]. Both
  tips stand. The second is named for its own corner, and the first is `Merged` of
  both, so the second wedge's corner is cited at two vertices.

Measured on main before PR 12302 and by the review of that PR, whose rule changes
neither. The scenes are `one_low_180` and `one_under_180` of
`review-probes/two-tips-12302/gen.py` (`gen.py one 0`) at `dabf7d097d6`.

## The cause, by reading

`Flush::vertices_at` (`crates/editor-core/src/names/emit_union.rs`) takes each member
vertex at the point that lies on a member face held round the finished vertex. The
joined floor holds a face of the second wedge from further out, though near the origin
the box has taken that wedge's floor. So the reading is of the whole face where it
ought to be of the face at the point.

`Flush::others_corners` does not help. With one finished vertex on the point there is
nothing to tell apart. With two, the floor is held at the first alone, so it counts
as a face that tells for the second wedge's corner, and the first is one of its holders.

## Done when

Each of the two scenes cites the second wedge's corner at its own vertex or at none,
in every order, and
`two_members_corners_that_meet_on_a_joined_face_keep_their_own_names`
(`crates/editor-core/tests/union_pinch_member_order.rs`) keeps its names.
