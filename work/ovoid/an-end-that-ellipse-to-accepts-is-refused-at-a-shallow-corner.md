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
where the two cross `d/sin φ` from the corner. Past the band's escalation the planar
reader reads it as a meeting of its own (`not_at_the_found`,
`crates/geom-brep/src/curve_pair/pose.rs`), and validation refuses the loop. So a user
can draw a loop that every door accepts and that is then refused.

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

It is the rule that `seg` has for a line and a circle, and the reader before it
accepted loops that cross in earnest, so the rule stands. What is owed is on the door's
side.

**Closes when** the door gives an end that validates (its leg taken to the foot on the
arc, or the shallow corner refused at the door with a recourse), or it is ruled that
such an end refuses at validation, and the row above has its *Not yet* taken out.
