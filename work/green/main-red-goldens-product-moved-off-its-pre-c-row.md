---
id: main-red-goldens-product-moved-off-its-pre-c-row
kind: issue
title: Main red (slow set): golden.cad's product moved off its PRE_C row, 154 words before and after
status: open
opened: 2026-12-25
---


`intent_s2_c_world::the_migrated_world_is_the_pre_c_product`
(`crates/editor-core/tests/intent_s2_c_world.rs:160`) is red on main at
`01cd9885e8a`, at the default ε. It stops at `golden/golden.cad`, the first
row that differs, so the rows after it are unread:

| pinned | read |
|---|---|
| `8853ddff30bcec28/154` | `200ec33b3cae82e8/154` |

**When.** The row was last green, as far as the tracker says, when its other
rows were re-cut on 2026-12-23 (`0b326e8d231`). `46bfed604e9` (2026-12-24)
reads the moved value. `golden.cad` itself last changed on main in PR 7094,
so the kernel moved it. PR 10860 respells one step of the file, and reads the
same value as main. Not bisected.

Reproduce:
`cargo nextest run -p editor-core --ignore-default-filter -E 'test(=intent_s2_c_world::the_migrated_world_is_the_pre_c_product)'`
(about 40 s).

Done when the merge that moved it is named, and the row is re-cut because the
move is judged right (the count of words is the same, as an order-only move's
is) or the move is undone.

**Bracket.** It passes on main at `f78e733a564` (PR 10656's merge), and
`46bfed604e9` is red. What moved it merged between those two.
`main-red-the-golden-files-migrated-world-digest-moved.md` is the same red.
(REACHHOLD, 2026-12-25; run locally at the default ε, `opt-level` 1.)
