---
id: halves-taken-out-of-a-placed-group-are-not-added-back
kind: issue
title: Halves taken out of a placed group one by one cannot be added back once none of that half is left
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found in the last look at PR 11039. Split each member of a pattern, and place a group that lists the halves. Take the upper halves out of the group one by one. Once none is left, "Add to the product" on one of them is refused: it is several bodies, and is to be united into one body first. So what was taken out cannot be put back but by undo.

A plain pattern in the same place comes back, and so does a half taken out of the product's own list.

**Cause.** With no upper half listed, nothing says that the group had them, and the add goes on to place the family of halves by itself. `placeable` (`crates/viewer/src/session.rs:11064`) admits a family only where its node is a placement's copy (`moves_copies`). By reading, what a subtract makes of each member meets it too.

The same test refuses a pattern of such a family ([a pattern of copies each cut](a-pattern-of-copies-each-cut-is-refused.md)).

**Closes when** a half taken out of a placed group goes back into it by one press, the last one included, with a row for a split of each member and one for a subtract of each.
