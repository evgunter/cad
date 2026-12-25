---
id: a-list-entry-cannot-say-the-copies-of-one-member
kind: issue
title: A list entry cannot say this member's copies in a grid, so a count typed later adds copies of a member that the list leaves out
status: dispatched
opened: 2026-12-25
priority: P1
cost: H
---

A list that does not show a row whole gets, when the row is patterned, the copies of the members that it shows (PR 10938, `crates/viewer/src/lists.rs`). They are written for the count of the press, and a count typed later at the grid does not change what is written.

- **`[…P less P[0], d]`** becomes `[…G less G[0,0], G[0,1], d]` for two copies. With three, `G[0,2]` comes in, a copy of a member that the list left out: 32 cm³ where 28 is right.
- **`[P[1], P[2], d]`** becomes `[G[1,0], G[1,1], G[2,0], G[2,1], d]`. With three, `G[1,2]` and `G[2,2]` are not in the list: 20 where 28 is right.
- **With one copy both fail**: the entries name members that the grid no longer has. The panel has no offer for it.

The tool says before the press what a larger count does in each kind of list.

An entry reads one member, or a family with members left out (`Spell`, `crates/editor-core/src/operand.rs`). There is none for the members of `G` whose first key is 1, to read or to leave out.

**Closes when** an entry can say that, the press writes it, and the three cases above are right, with a row for each.
