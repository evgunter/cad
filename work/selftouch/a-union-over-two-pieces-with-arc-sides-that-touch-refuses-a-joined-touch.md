---
id: a-union-over-two-pieces-with-arc-sides-that-touch-refuses-a-joined-touch
kind: issue
title: A union that joins two pieces of an operand refuses JoinedTouchUnsettled where one of the two has a round side near the other
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**Measured** over BOXFINISH's four drawn sets (207,151 operations): 30 refuse `JoinedTouchUnsettled`, in ten
documents. 26 of them, in nine documents, are one reading of the operand's census: a curved face of one piece is within
reach of the other, and nothing says whether they touch (`Undecided::CurvedWithinReach`,
`crates/topo/src/census.rs`). They are 24 unions and 2 differences: lumps and holed plates of a grid, some with an arc
for a side, that touch at corners and that the other operand joins. The other four are one document, two solids of which
one has every corner on the other's boundary.

The least pose is a row already: two halves of a rod that touch at two points, united with a bar
(`a_union_that_joins_two_halves_that_touch_at_points_refuses`,
`crates/sweep/tests/an_op_settles_how_the_pieces_it_joins_meet.rs`). That the drawn ones are the same is read from the
refusal's words, and not traced.

The refusal is right as long as the census cannot look. The reader that it lacks is
`census-cross-solid-curved-pairs-undecidable-on-shell-results` (REACH's, parked).

**Plain unions turn on their order by it** (BORDERS, 2026-12-29, from the runs of PR 11252 on main `8be4fa1db06`).
Eighteen orders in two sets of drawn unions built on main of 2026-12-26 and refuse since `7c1340ecff5`, which asks the
question. The other orders of the same parts still build:

- sectors of one rod, 0..100, 80..200 and 150..260 degrees, and a post through them: 6 of 24 orders refuse;
- the same with 0..100, 100..200 and 150..260 degrees: 6;
- three quarters of an extruded rod and a post: 6.

An order that brings the parts together before the post never holds two pieces, and so is never asked. So the priority
is P1 from here on.

## Done when

A union whose operand's pieces touch at a corner where one of them has an arc for a side builds, with the touch settled,
or refuses for a touch that is there.
