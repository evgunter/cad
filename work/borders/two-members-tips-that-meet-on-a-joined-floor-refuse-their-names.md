---
id: two-members-tips-that-meet-on-a-joined-floor-refuse-their-names
kind: issue
title: Two members whose tips meet at a point of a floor that a third member joins flush refuse their union as a kernel bug
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
---

## What a user meets

One `Union` of three members refuses in all six orders:

> a copy of a corner held as several meets no recorded discard between them

- **Two wedges on z = 0**, each rising from its tip, so that only the tip is at
  the origin: half width 0.35 and height 0.5 at 2.2 from the tip, one along
  azimuth 0 and one along 1.6 rad.
- **A square frame** over [-3, 3] squared less [-1.5, 1.5] squared, heights 0
  to 1. It joins the far ends of the wedges, and its floor is flush with theirs.

It refuses so with the wedges opposite each other too. Each of these builds in
every order: the tips 0.1 apart; one wedge raised by 0.1; the frame's floor 0.2
lower; no frame.

Measured by the review of PR 11379 at ε 1e-9, on that PR's `6f55b78b4a` and on
main `260007cb36`. The scene is `two` of
`analysis/review/pinched-members/pg.py` at `2e80b36178d`.

## The cause, by reading

The finished body has two vertices at the origin, and both lie on the one joined
floor, which cites both members. So `vertices_at` (`names/emit_union.rs`) gives
each of them both tips, one per member. PR 11379's `descended` chooses among the
vertices of **one** member only, so the two finished vertices read as one corner
held twice. Not traced with a print.

## Done when

The scene names in every order, with one table, and each of the two vertices has
the name of its own wedge's tip. The four controls keep their names.

## Read 2026-12-26 (nothing run)

The code agrees with the cause given above. `Flush::vertices_at`
(`crates/editor-core/src/names/emit_union.rs`) collects from every member whose
face a face at the vertex holds, so a joined floor brings in both wedges. In
`descended` the test is on two names within one member's list, and each wedge has
one vertex there, so its list passes whole and `said` is never asked.

Why it then refuses: `dividing` (`crates/editor-core/src/names/borders.rs`) gives
a copy a wall only from an obstacle that borders two or more copies. Two tips of
two wedges have no lost region that borders both (likely, as nothing was cut
between them), so a copy's set is empty and `split_corner` refuses.

Next step: ask `said`, the member vertices that the fold's name descends from,
across members as well. To check first: a finished vertex where two members'
corners truly run together must still get both, so the fold's name there has to
cite both.

## Closed (2026-12-29)

The cause was as read: each of the two finished vertices took both members'
corners off the joined face. Where the finished body has several vertices on a
point, a member's corner is now that of the vertex that holds a face of it which
not all of them hold (`Flush::others_corners`, `names/emit_union.rs`). It is read
off the finished body, so no order of the members shows. The fold's name, which the
note above would have asked, is not.

`two_members_corners_that_meet_on_a_joined_face_keep_their_own_names`
(`crates/editor-core/tests/union_pinch_member_order.rs`) holds the two wedges, the
wedges opposite each other and the walls that close a ring, in all six orders.
