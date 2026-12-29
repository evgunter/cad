---
id: an-add-of-a-whole-pattern-replaces-a-member-added-beside-its-union
kind: issue
title: An add of a whole pattern replaces a member that was added beside its union
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the third look at PR 11027 (m2, probe `r9` in `mod second_look_11027`, `crates/viewer/tests/lists_keep_their_entries.rs` on `doors/one-member-of-a-listed-family-review-3`).

A pattern of three stands in its own space, and a union there uses member 0. Add member 0 to the product, which stands beside the union, and add the pattern, so that all three are in. The pattern's button in the graph then offers "Place Union into the world and add to the product". The press puts the union in the group's list and takes member 0 out of it, and the button does not say the second.

A click on one member that is in is held as in already (`an_add_of_a_member_that_is_in_is_held`). For the whole pattern the door asks for what the lists have (`group::Asked::AsListed`), and `AsNow::read` replaces each member that a feature took with what it has become. That is the rule for a list written before the feature was made, and main does it too, by reading. The list does not say which of the two a member is.

Since PR 11262 the button says it: "Place Union into the world and replace the pattern[0] with Union in the product". And where the product has the union already, the add is held. The press is as it was. It takes out a cut's tool too, which the control had just said to add by itself: with a cut of 0 by 1 and a shell of 2 in, add box 1 by itself, and the add of the pattern takes it out again (3.000 boxes to 2.000).

**Done when** the press leaves a member that was added beside the feature, or it is decided that it goes, and a row does that.
