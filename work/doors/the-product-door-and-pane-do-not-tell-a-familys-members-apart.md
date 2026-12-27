---
id: the-product-door-and-pane-do-not-tell-a-familys-members-apart
kind: issue
title: The product's button and pane answer for a whole family where the product lists only some of its members
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: M
---

Found by the unit `doors/lists-keep-their-entries`. The product lists `P[1]` and `P[2]`, two members of a pattern of three, written out.

**The door.** `Door::of` (`crates/viewer/src/session/product.rs`) asks `world::product_reads`, which answers the family for a member read. So adding `P`, or member 0 clicked in the picture, is refused "in the product" though member 0 is not in it.

**The pane.** `product_ui` (`crates/viewer/src/pane/properties.rs`) reads `world::product_read_of` the same way: member 0, drawn tinted as outside the product, is said to be "in the product" and offered **Take out of the product**. The press is refused (`Refusal::NotInTheProduct`), and takes nothing.

**A group's list.** For a member of a `⊔` that the product reads a copy of, `group::body_picked` answers the entry's port and not its member, so taking one listed member out of the group takes every entry of that family.

`lists::shows` answers which members an entry shows, so each of the three can ask it. What "take member 1 out" does to a family listed whole waits for the ruling on `a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it`.

**A family listed less a member reaches the same door.** The ruling is in: a list may leave members of a family out by key (DESIGN `[repetition]`). Combine member 0 of a pattern in the product, then delete the combine. A union continues nothing (`REFERENCES.md` DM6), so the product lists the family less member 0, and member 0 is drawn outside it. Pressing **Add to the product** on member 0 is refused as in the product already, so the window has no way to put it back but an undo, or taking the family out and adding it again. Adding a left-out member should drop its key from the entry, unless a feature still reads that member (`group::members_taken`). Taking one member out of a family listed whole is the reverse: the entry leaves it out.

*Built (the implementer):* `group::in_product` is the one answer to whether the product lists a body and which of its members show, for the product's own list and for a group's. The button, the press, the pane and the way out ask it. An entry that shows nothing is an entry still. `lists::with_member`, `with_the_family` and `without_member` write the list back. `group::body_picked` answers the member of a listed family that a name is of.

**An add of one member adds that one**, also where the product lists none of its family (review of PR 11027, M1). The door is told how much is asked for (`group::Asked`), and answers for that: it does not bring the pattern and cut the list down after.

**A copy of one member in the world is that member** (second look at PR 11027, M1). It was counted as a copy of the pattern, so an add of another member landed and added nothing.

**An add of the pattern writes one entry of it**, and the members listed by themselves go into that (second look, M2). So the product follows the count.

**In a group too.** A member taken out of a family that a group lists is drawn outside the product, in the group's own space, and one press puts it back in the group's list. A pattern used up by features that were deleted comes back into that list (M2). One that a person took out whole, a member at a time, has left the list: an add brings it as a copy of its own, as it does a single body taken out of a group.

**A pattern emptied by hand loses its entry**, whatever else the list shows (ruled in that review): no result stands in a member's place, so a larger count adds nothing. The entry stays while a feature still reads one of the members.

An add of the family leaves out a member that a feature still reads. An add of that member by itself puts it in beside the feature's result, as an add of a whole body that a feature has read does, and the button says what it stands beside; the at-rest check reports what they share.

**Taking the left-out member out empties the product** (review of PR 10573, m5). Combine member 0 and delete the combine: the product lists the family less member 0. Now **Take out of the product** on member 0 takes the whole entry, members 1 and 2 with it. The refusal above is only for members written out. *Answered*: `lists::without_member` takes out the member asked for, and refuses one that the list does not show.

**A family used up by combines that were deleted cannot be added back** (second review of PR 10573, probe `y1` on `doors/one-member-of-a-listed-family-review`). Unite each of the three boxes of a pattern in the product with a body of its own, and delete the three unions, in any order. The product lists `[…xs less xs[0], xs[1], xs[2]]` and gathers to nothing, and the boxes are drawn outside it. **Add to the product**, on the family or on a member, is refused as in the product already. "Take out of the product" and then "Add" is the way back. The door should ask what the entry holds, and not whether the family is named (`Door::of`, `crates/viewer/src/session/product.rs`). *Answered*: `Way::of` in that file asks which members the list shows before the door does.

**Two entries of one family that leave out different members** show a new member twice (the same review, by inspection): `[…xs less xs[0], …xs less xs[1], xs[2]]`, whose count is raised.

**Done when** a member goes in and out by itself, and, after the three deletes, adding the family brings all three back, and adding a member brings that one.

## Closed

PR 11027. What is left, two entries of one family that leave out different
members, is `two-entries-of-one-family-that-leave-out-different-members-show-a-new-one-twice`.
