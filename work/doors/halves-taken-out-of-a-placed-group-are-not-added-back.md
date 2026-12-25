---
id: halves-taken-out-of-a-placed-group-are-not-added-back
kind: issue
title: Halves taken out of a placed group one by one cannot be added back once none of that half is left
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
pr: 11186
---

Found in the last look at PR 11039. Split each member of a pattern, and place a group that lists the halves. Take the upper halves out of the group one by one. Once none is left, "Add to the product" on one of them is refused: it is several bodies, and is to be united into one body first. So what was taken out cannot be put back but by undo.

A plain pattern in the same place comes back, and so does a half taken out of the product's own list.

**Cause.** With no upper half listed, nothing says that the group had them, and the add goes on to place the family of halves by itself. `placeable` (`crates/viewer/src/session.rs:11064`) admits a family only where its node is a placement's copy (`moves_copies`). By reading, what a subtract makes of each member meets it too.

The same test refuses a pattern of such a family ([a pattern of copies each cut](a-pattern-of-copies-each-cut-is-refused.md)).

*Built (the implementer), on PR 11186:* the product's door asks `repeatable` in that file, which takes any family, so the halves and the cut copies come back one by one, the last one taken included. They come as a pattern and a single body do, as bodies of their own and not in the group: `what-is-taken-whole-out-of-a-moved-group-comes-back-beside-it` asks whether that is the place a person expects.

**Closes when** a half taken out of a placed group comes back into the product by one press, the last one included, with a row for a split of each member and one for a subtract of each.
