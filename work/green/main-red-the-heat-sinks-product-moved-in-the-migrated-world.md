---
id: main-red-the-heat-sinks-product-moved-in-the-migrated-world
kind: issue
title: the_migrated_world_is_the_pre_c_product is red on main: heat_sink's product moved
status: open
opened: 2027-01-02
priority: P2
cost: E
---

Seen while merging main into the import node's branch, and then on main alone:
at `5aeb87b12b3af8d20c3b9b2e897d63ffda6c6c7b`,
`intent_s2_c_world::the_migrated_world_is_the_pre_c_product`
(`crates/editor-core/tests/intent_s2_c_world.rs`, a slow row) fails with

```
heat_sink: the product moved
  left: "9c3accc8a40a6242/268"
 right: "986dd0b900fe3d32/268"
```

at the default ε, opt as `test` builds it, `RUST_MIN_STACK=67108864`, on a
cloud box. It stops at the first document that moved, so a later one may have
moved too. It was red at `90cf92455ef` with the same digest. The change that
moved it is not looked for here.

## What closing it takes

The change that moved it, whether the new body is right, and then the pin.
