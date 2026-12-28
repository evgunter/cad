---
id: a-pattern-that-its-own-space-uses-whole-is-not-added
kind: issue
title: A pattern that a feature of its own space uses whole cannot be added to the product
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found while fixing what the third look at PR 11027 found (`crates/viewer/src/session/product.rs`, `Bench::write_group`).

A row of three stands in its own space, and a pattern there repeats it into a grid. With neither in the product, **Add to the product** on the row is refused with `Refusal::NotBroughtIn`. It should go in beside the grid, as one member does and as a body in the world does. Once the grid was added and taken out again, the row can be added.

**Cause.** The door writes a `⊔` of the row in that space, and `group::lists_each_body_once` finds that a feature has taken the row whole, so the list would show the grid in its place. The same check is on main, by reading. For one member asked for, the list lets that member stand beside what uses it (`AsNow::beside`). To do that for the whole, the next press on the group must not put the grid in place of the row either (`an-add-of-a-whole-pattern-replaces-a-member-added-beside-its-union`).

**Done when** the row goes in, its button says what it stands beside, and a row does it for a grid and for a union of the whole.
