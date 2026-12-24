---
id: a-union-of-bodies-in-two-lists-turns-on-the-pick-order
kind: issue
title: A union of two bodies that placed lists share gives a different product by which is picked first
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of PR 10530 (its probe `k2_several_lists`, on `doors/lists-keep-their-entries-review`). Main has the same.

One list `[a, b]` is placed, and another, `[b, d]`, is placed far away. `a ∪ b` gives 11 cm³ and `b ∪ a` 21: the result takes the place of the first operand that the product shows (`lists::Plan`, `crates/viewer/src/lists.rs`), `a` is shown once and `b` twice.

A union has no first operand to a person, so its product should not turn on the order of the picks.

**Two more, with a list on both sides of a cut** (the review of PR 10758, probe `q1_shaping`): `l = [b, d]` and `c` loose, the products `[l − (a − l), c]` and `[a − l, l, c]`. `c ∪ b` and `b ∪ c` do not end alike.

**Closes when** both orders give one product, with a row for each.
