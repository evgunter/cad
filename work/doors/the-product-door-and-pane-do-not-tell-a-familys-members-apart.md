---
id: the-product-door-and-pane-do-not-tell-a-familys-members-apart
kind: issue
title: The product's button and pane answer for a whole family where the product lists only some of its members
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by the unit `doors/lists-keep-their-entries`. The product lists `P[1]` and `P[2]`, two members of a pattern of three, written out.

**The door.** `Door::of` (`crates/viewer/src/session/product.rs`) asks `world::product_reads`, which answers the family for a member read. So adding `P`, or member 0 clicked in the picture, is refused "in the product" though member 0 is not in it.

**The pane.** `product_ui` (`crates/viewer/src/pane/properties.rs`) reads `world::product_read_of` the same way: member 0, drawn tinted as outside the product, is said to be "in the product" and offered **Take out of the product**. The press is refused (`Refusal::NotInTheProduct`), and takes nothing.

**A group's list.** For a member of a `⊔` that the product reads a copy of, `group::body_picked` answers the entry's port and not its member, so taking one listed member out of the group takes every entry of that family.

`lists::shows` answers which members an entry shows, so each of the three can ask it. What "take member 1 out" does to a family listed whole waits for the ruling on `a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it`.
