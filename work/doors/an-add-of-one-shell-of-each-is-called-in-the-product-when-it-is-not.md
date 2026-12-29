---
id: an-add-of-one-shell-of-each-is-called-in-the-product-when-it-is-not
kind: issue
title: An add of one shell of each says that it is in the product when only the others are
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by the last look at PR 11262 (`review/pr-11262/report-3.md` on `doors/one-member-of-a-listed-family-review`, probe `t_gla`, the list less 1). The false sentence is main's.

A placed group in the product lists a pattern of three less member 1, as a pattern of the shells of 0 and 2. The add of the first pattern says, rightly, "member 1 is used by member 1 of Shell, which the product does not have: add that instead". The add of that shell says "in the product already", with 2.464 boxes there and shell 1 not among them.

`Door::of` (`crates/viewer/src/session/product.rs`) answers so for a group whose list is written and whose copy the product has, and does not ask whether the member asked for is shown.

**Done when** that add brings shell 1, or says why it does not, and a row does it.
