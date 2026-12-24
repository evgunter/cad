---
id: main-red-golden-cads-product-moved-in-the-migrated-world-row
kind: issue
title: main red: the_migrated_world_is_the_pre_c_product finds golden.cad's product moved
status: open
opened: 2026-12-24
priority: P1
---


Found by PERF while running the slow set for `work/perf/a-cut-renames-every-face-it-keeps.md`.
On main `b8dfdab27` (`cargo test -p editor-core --all-features`, f64, the
default ε), `intent_s2_c_world::the_migrated_world_is_the_pre_c_product`
(`crates/editor-core/tests/intent_s2_c_world.rs:160`) fails at its 36th
record: `crates/editor-core/tests/golden/golden.cad: the product moved`,
`200ec33b3cae82e8/154` against the recorded `8853ddff30bcec28/154`
(`intent_s2_c_world.rs:80`). The count of words is the same.

The row stops at the first record that moved, so whether the four files
after it still agree is not known. `print_product_rows` prints every row.

**What it may be, not checked:** the document has a full tube, and
`0b326e8d2` and `69437add8` re-cut four other full revolves' records in the
same table at PR 9413's arena order (the same points in another order). This
one stood behind them. Whoever re-cuts it says whether only the order moved,
as the note on `PRE_C` asks.
