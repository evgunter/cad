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

**A family listed less a member reaches the same door.** The ruling is in: a list may leave members of a family out by key (DESIGN `[repetition]`). Combine member 0 of a pattern in the product, then delete the combine. A union continues nothing (`REFERENCES.md` DM6), so the product lists the family less member 0, and member 0 is drawn outside it. Pressing **Add to the product** on member 0 is refused as in the product already, so the window has no way to put it back but an undo, or taking the family out and adding it again. Adding a left-out member should drop its key from the entry, unless a feature still reads that member (`group::taken_alone`). Taking one member out of a family listed whole is the reverse: the entry leaves it out.

*Built (the implementer):* `lists::members_shown` answers which members of a family a list shows, and the button, the pane and a group's list ask it. `lists::with_members` and `lists::without_member` write the entry back. `group::body_picked` answers the member of a listed family that a name is of.

**In a group too.** A member taken out of a family that a group lists is drawn outside the product, in the group's own space, and one press puts it back in the group's list.

**A family taken out a member at a time keeps its entry**, less them all, while the list shows another body, as one used up by features does, so the order of the two does not matter. A list that would show nothing goes.

**Taking the left-out member out empties the product** (review of PR 10573, m5). Combine member 0 and delete the combine: the product lists the family less member 0. Now **Take out of the product** on member 0 takes the whole entry, members 1 and 2 with it. The refusal above is only for members written out. *Answered*: `lists::without_member` takes out the member asked for, and refuses one that the list does not show.
