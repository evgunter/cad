---
id: main-red-golden-cads-product-moved-in-the-migrated-world-row
kind: issue
title: main red: the_migrated_world_is_the_pre_c_product finds golden.cad's product moved
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-25
---


Found by PERF while running the slow set for `work/perf/a-cut-renames-every-face-it-keeps.md`.
On main `b8dfdab27` (`cargo test -p editor-core --all-features`, f64, the
default ε), `intent_s2_c_world::the_migrated_world_is_the_pre_c_product`
(`crates/editor-core/tests/intent_s2_c_world.rs:160`) fails at its 36th
record: `crates/editor-core/tests/golden/golden.cad: the product moved`,
`200ec33b3cae82e8/154` against the recorded `8853ddff30bcec28/154`
(`intent_s2_c_world.rs:80`). The count of words is the same.

The row stops at the first record that moved. The four files after it still
agree with their records (`print_product_rows` prints every row).

**What it may be, not checked:** the document has a full tube, and
`0b326e8d2` and `69437add8` re-cut four other full revolves' records in the
same table at PR 9413's arena order (the same points in another order). This
one stood behind them. Whoever re-cuts it says whether only the order moved,
as the note on `PRE_C` asks.

## Closed (GREEN, lane B, round 9)

Bisected locally (`--all-features`, the default ε) to SHELL's PR 10439 (`e7e96891d8c`; green at `a49f608ca5b` just before it, as in the 12-24 nightly). That PR leaves a shell's opened face where it is, and golden.cad holds a shell. Its product, printed point by point at both merges, is the same 50 points bit for bit, with the same counts (4 solids, 45 faces, 88 edges, 50 vertices); only four of the cavity's points at the opening (arena slots 45, 47, 48 and 49) are minted in another order. So the record is re-cut to `200ec33b3cae82e8/154` with that note, as `PRE_C` asks.
