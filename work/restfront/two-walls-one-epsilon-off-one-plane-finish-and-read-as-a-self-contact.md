---
id: two-walls-one-epsilon-off-one-plane-finish-and-read-as-a-self-contact
kind: issue
title: Two walls that meet one ε off flat finish as one wall, and the body then reads a self-contact or does not re-import
status: open
opened: 2026-12-26
priority: P4
cost: M
---

Found by the review of PR 10868, and the same with and without it.

A sketch with two 1 m sides end to end, the outer end of one moved across them
by d, extruded 0.4 at ε = 1e-9. The two sides are read as one wall, with no
edge between them.

| d | tier 3 | embedded | exported and imported |
|---|---|---|---|
| 0.2 ε to 0.9 ε, either way | passes | yes | comes back |
| 1 ε, to one side | passes | `Refused(Sliver)`, `ClearanceRead::SelfGap` | not looked at |
| 1 ε, to the other | passes | yes | refuses: a printed curve 1.0000000000000003e-9 m from the one built |

So a wall that stands off its own corner by all of ε passes the gate, and the
readers after it have nothing left for their rounding. Two sides of 1 m and
5 m refuse at the profile (`ChordSide`) at every one of these.

Whoever takes it decides whether the profile, which calls the two sides one
line, should leave room below ε for what is read of the wall later, or whether
the two readers should.
