---
id: an-end-that-ellipse-to-accepts-is-refused-at-a-shallow-corner
kind: issue
title: An end that ellipse_to accepts is refused by validation where the next line leaves the arc at a shallow angle
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`ellipse_to` accepts an end that stands up to ε off the ellipse. Where the line that
closes the loop leaves the arc at an angle `φ`, an end `d` off the arc puts the place
where the two cross `d/sin φ` from the corner. Validation takes that for the corner's own
where the two part by up to `ε/√2` before it, and refuses the loop where they part by more
([`a-corners-own-crossing-is-refused-by-the-plane-reader`](a-corners-own-crossing-is-refused-by-the-plane-reader.md)).
So a user can draw a loop that every door accepts and that is then refused.

**Measured**, on `an_accepted_end_is_accepted_by_validation`
(`crates/profile/tests/ellipse_to.rs`): slender ellipses with ends 0.9ε off, each loop
drawn from either end. At each of ε 1e-6, 1e-9 and 1.37e-12:

| the end | `0.9/sin φ` | loops | refused |
|---|---|---|---|
| outside the arc | under 10 | 244 | 0 |
| outside | 10 or more | 236 | 117 |
| inside | under 10 | 244 | 0 |
| inside | 10 or more | 236 | 0 |

All 117 are on ellipses whose axes are 100 and 1,000 to 1. The refusal is
`MeetingUndecided` or `MeetingUnread` near the band's edge and `NonSimple` past it. The
piece that the two enclose between the corner and the crossing is less than ε deep.

The refusal tells the way out, to put the corner exactly on both curves, and each of
the 117 validates so. `ellipse_to`'s own docs say that such an end may still refuse.

The piece is within ε of nothing, so such a loop is owed its validation (DESIGN
`[topology.census]`). `seg` still refuses it for a line and a circle.

**Closes when** the row above does, or the door gives an end that validates (its leg taken
to the foot on the arc, or the shallow corner refused at the door with a recourse), and
the test above has its *Not yet* taken out.
