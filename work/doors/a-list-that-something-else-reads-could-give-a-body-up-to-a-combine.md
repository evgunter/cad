---
id: a-list-that-something-else-reads-could-give-a-body-up-to-a-combine
kind: issue
title: A list united with a body it lists is refused where something else reads the list, with the steps in words
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Follows the review of PR 10530. `l ∪ b`, where `l` lists `b`, takes `b` out of `l` first, so it is refused where something else reads `l` (a placed copy of it, a feature on it: `lists::Why::ReadBy`): that reader would lose `b`. The refusal names the reader and says to take `b` out of the list first, or to combine without it.

A press could land it: the union reads `l` as it is, which holds `b` already, so `b` is only repeated. Two things stand in the way: the kernel refuses some such unions by operand order (`work/splitdoor/a-union-of-a-list-and-an-overlapping-body-it-holds-depends-on-the-order.md`), and `l − b` does need the list without `b`.

**A second case, where main lands** (the review of PR 10530): `c ∪ x` with `x = ⊔[⊔[c, b], ⊔[c]]` is refused, since taking `c` out empties the inner `⊔[c]`; main gives 5 cm³. An emptied list inside an operand could go out of the one that lists it, as one outside an operand does.
