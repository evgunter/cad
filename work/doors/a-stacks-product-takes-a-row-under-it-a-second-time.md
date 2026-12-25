---
id: a-stacks-product-takes-a-row-under-it-a-second-time
kind: issue
title: The product that lists a pattern of a grid takes the row under the grid a second time, whole or by member
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found in the last look at PR 11027. A row of three, its pattern (a grid), and a pattern of the grid (a stack), which is in the product: 12 boxes. "Add to the product" on a member of the row gives 13, with a box drawn twice in one place. On the whole row, with the row in the world, it gives 15; with the row in its own space it is refused as not brought in, which says nothing of why. On the grid the answer is right: it is in the product.

**Cause.** `repeated_in_world` (`crates/viewer/src/group.rs`) looks at the patterns of the family asked for, and not at the patterns of those.

**Closes when** each member that a pattern at any depth has where it stands counts as in the product, with a row for three deep, by volume.
