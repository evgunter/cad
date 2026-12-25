---
id: a-left-out-first-copy-is-drawn-over-the-body-that-stands-for-it
kind: issue
title: The first copy of a member that a feature stands for is drawn, tinted as outside the product, in the same place as that feature
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Seen in the app while driving the unit that gives a list a row (`a-list-entry-cannot-say-the-copies-of-one-member`). A row of four, member 1 cut by member 2, and then a pattern of the row. The product is right: `[…G less G[1,0] less G[2], cut]`. The cut has the place of `P[1]`, and the pattern's `G[1,0]` has it too. No operation reads `G[1,0]`, so the picture draws it (`Picture::drawn`, `crates/viewer/src/world.rs`), tinted as outside the product, over the cut. The cut looks as if it were outside the product, and a click may take either one.

Before the pattern this does not show, because the cut reads `P[1]`, and a member that an operation reads is not drawn.

The same follows from the list that was written before that unit, which left out `G[1,0]` by its own key.

**Closes when** the body that stands for a left-out copy is the one drawn and picked in its place, with a row by pixels or by pick.
