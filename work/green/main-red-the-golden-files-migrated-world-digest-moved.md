---
id: main-red-the-golden-files-migrated-world-digest-moved
kind: issue
title: Main is red on the_migrated_world_is_the_pre_c_product: golden.cad's product digest moved
status: open
opened: 2026-12-24
---


Met by MSOLVE's PR 10857, which does not move it: main's own `f5fdd8adbf`,
built and run beside that branch, fails with the same digest.

`editor-core::all intent_s2_c_world::the_migrated_world_is_the_pre_c_product`
(slow set, `crates/editor-core/tests/intent_s2_c_world.rs:160`), at the
default ε:

> crates/editor-core/tests/golden/golden.cad: the product moved
>   left: "200ec33b3cae82e8/154"
>  right: "8853ddff30bcec28/154"

The row stops at the first document that differs, so documents after it in
the corpus's order may have moved too. The fed count (154) is unmoved. It
failed on that branch while its base was `29d1dd5fb` too. Which merge moved it was not looked for, nor
whether the move is a rounding or a shape.

`RUST_MIN_STACK=8388608 local-scripts/test-fast.sh -p editor-core --test all the_migrated_world_is`

**Bracket.** It passes on main at `f78e733a564` (PR 10656's merge), and
`f5fdd8adbf` is red. What moved it merged between those two.
`main-red-goldens-product-moved-off-its-pre-c-row.md` is the same red.
(REACHHOLD, 2026-12-25; run locally at the default ε, `opt-level` 1.)
