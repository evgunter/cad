---
id: a-button-does-not-say-that-what-a-body-was-made-of-cannot-be-told
kind: issue
title: The add button does not say when it puts a body beside others because what it was made of cannot be told
status: open
opened: 2026-12-30
priority: P3
cost: E
---

Found by the second look at PR 12199.

Where the members that a feature's list takes cannot be worked out (`made_into`, `crates/viewer/src/group.rs`), an add of its body takes nothing out of the product, by ruling: a body that is there twice is seen, and a lost one is not. The button then says only "add to the product", as for a body that takes no place. It should say that the bodies stay since what this one is made of cannot be told.
