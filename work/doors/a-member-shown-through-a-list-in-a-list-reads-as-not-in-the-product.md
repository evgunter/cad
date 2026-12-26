---
id: a-member-shown-through-a-list-in-a-list-reads-as-not-in-the-product
kind: issue
title: A member that the product shows only through a list inside its list reads as not in the product
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by the review of PR 11027 (N1, probe `a5`). In the world, `l = […xs]` and the product lists `[l, beside]`. Each member of `xs` is in the product through `l`, but `group::in_product` (`crates/viewer/src/group.rs`) asks the product's own entries alone, and answers that it is not. **Add to the product** then lists the member beside `l`, so it is there twice, and the at-rest check says so.

By inspection main before PR 10573 does the same. No press is known to write such a list in the world; a person can.

**Two groups that each list some of one pattern** are the same gap (second look at PR 11027, probe `p7`). The product has a group with `xs[0]` and another with `xs[1]`. `in_product` answers by the first group that shows any member, so member 1, clicked, reads as not in the product, and an add puts it in the first group too.

**Done when** `in_product` goes down the lists that the product's list has, as it does for a group's, asks every group that lists the pattern, and a member shown there is said to be in the product.
