---
id: a-grid-that-stands-off-its-row-keeps-the-row-out-of-the-product
kind: issue
title: A grid with no copy on its row still counts the row as in the product, so the row cannot be added
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11073
priority: P2
cost: E
---

Found in the last look at PR 11027. A row in the world, and a pattern of it whose slide is typed as `(k + 1) * 40 mm`, so that no copy stands on the row. The grid is in the product. "Add to the product" on the row, or on one member, is refused as in the product already, and nothing else adds it. Before PR 11027 the row was added, which is right: the bodies are nine, in nine places.

**Cause.** `repeated_in_world` (`crates/viewer/src/group.rs`) takes the copy at the first value of a pattern's own index as the member itself. That holds for what the pattern tool writes, and not for a slide typed later. `stands_there` (`crates/viewer/src/lists.rs`) takes it so too.

**Closes when** a copy counts as the member only where it stands on it, read off the slides at that index or off the bodies, with a row for each reader.

**Cured** in PR 11073 for what is added to the product: `stand_in_for` (`crates/viewer/src/group.rs`) reads the placement's numbers at each copy, and a copy stands on the member where all are zero. `stands_there` still takes the first copy, which `a-third-pattern-forgets-that-a-feature-stands-for-a-left-out-copy` notes. The row for both is `a_row_under_a_pattern_is_added_where_no_copy_stands` (`crates/viewer/tests/rows_in_lists.rs`).
