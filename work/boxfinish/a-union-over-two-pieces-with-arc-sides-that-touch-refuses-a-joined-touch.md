---
id: a-union-over-two-pieces-with-arc-sides-that-touch-refuses-a-joined-touch
kind: issue
title: A union that joins two pieces of an operand refuses JoinedTouchUnsettled where one of the two has a round side near the other
status: open
opened: 2026-12-27
priority: P2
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

## Done when

A union whose operand's pieces touch at a corner where one of them has an arc for a side builds, with the touch settled,
or refuses for a touch that is there.
