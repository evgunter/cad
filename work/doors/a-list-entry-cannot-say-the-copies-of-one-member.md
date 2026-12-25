---
id: a-list-entry-cannot-say-the-copies-of-one-member
kind: issue
title: A list entry cannot say this member's copies in a grid, so they are written out and do not follow the grid's count
status: open
opened: 2026-12-25
priority: P2
cost: M
---

A list that shows some members of a row, `[P[1], P[2]]`, gets their copies when the row is patterned, each written out: `[G[1,0], G[1,1], G[2,0], G[2,1]]` (PR 10938, `crates/viewer/src/lists.rs`). A larger count typed later at the grid adds copies that the list does not show, and a smaller one leaves entries that read no member. The tool says so before the press.

An entry reads one member, or a family with members left out (`Spell`, `crates/editor-core/src/operand.rs`). There is none for the members of `G` whose first key is 1.

**Closes when** an entry can say that, the press writes it, and the count of the grid changes what the list shows.
