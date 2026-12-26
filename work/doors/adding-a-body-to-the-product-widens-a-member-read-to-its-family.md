---
id: adding-a-body-to-the-product-widens-a-member-read-to-its-family
kind: issue
title: Adding or removing any body rewrites a product that lists some members of a pattern to list all of them
status: closed
opened: 2026-12-24
priority: P0
branch: doors/lists-keep-their-entries
cost: M
closed: 2026-12-24
pr: 10530
---


Probed on main `0ac14118f` through the session's ops, by a designer
weighing `a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it`
(probe and log on the branch `analysis/design-fork/doors-combine-member`).

The product lists `P[1]` and `P[2]`, two members of a pattern of three.
Add another body `B` to the product, and member 0 comes back into it.

**Cause.** `world::product_reads` answers variables with no index, and
`write_product` rebuilds the list from that answer. Every entry that is
more than a plain read of a variable is lost in the round trip.

**Closes when** a gesture that adds or removes one body leaves every
other entry as it was written: a member read, a spliced family, a pick
and a source alike. The readers of `product_reads` that ask a different
question ("which bodies does the product show") are
`work/chrome/the-viewers-product-readers-know-only-a-direct-read-or-a-union.md`,
which wants one home for the answer; take the two together if one home
serves both.

## Found by the unit

- **The same loss had three more ways in**: `TakeFromProduct`, a group's last entry taken out, and `ProductIntoWorld`, which placed the whole family for a product that listed two of its members.
- **A product that was one piece of a copy** could not take a second body: the piece's anonymous variable would have had two readers.
- **One listed member clicked and taken out** took every listed member of its family. It takes that one now.

The product's own `⊔` is rewritten in place, so its entries keep their variables. Left to itself: `the-product-door-and-pane-do-not-tell-a-familys-members-apart`.
