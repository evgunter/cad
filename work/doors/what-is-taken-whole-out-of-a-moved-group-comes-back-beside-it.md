---
id: what-is-taken-whole-out-of-a-moved-group-comes-back-beside-it
kind: issue
title: What a person takes whole out of a group that was moved comes back at its own place, and not in the group
status: open
opened: 2026-12-25
priority: P2
cost: M
design: true
---

Found while closing `halves-taken-out-of-a-placed-group-are-not-added-back`, on PR 11186.

Place a group that lists a body, a pattern, or the halves of one, and move the group's copy. Take the body out of the group by hand, or the pattern or one half of it a member at a time until none is left. **Add to the product** then brings it as a body of its own, where it stands in its own space. The volume is right. But it stands apart from the group: with the group's copy moved 0.5 m, an upper half comes back 0.5 m from the lower half, which is still in the group.

One rule holds for all of them today, and a row asserts it for halves, cut copies and a pattern (`lists_keep_their_entries::halves_and_cut_copies_taken_out_of_a_group_come_back`). A member that is taken out while others of its pattern stay in the group does go back into the group's list.

**The ruling that this would change** (review of PR 11027, in `the-product-door-and-pane-do-not-tell-a-familys-members-apart`): a pattern that a person empties by hand loses its entry, whatever else the list shows. It was argued from the count: no result stands in a member's place, so a larger count adds nothing.

**Proposal.** An entry that a person emptied stays in a *group's* list, showing nothing, and an add puts the member back there, where the group stands. The product's own list goes on losing it, since the product has no place of its own to move. To weigh:

- a larger count would then bring a new member into the group, which the ruling was made to prevent;
- a single body has no entry that shows nothing, so it would need another way to be remembered, or would differ from a pattern;
- a half alone could go to the group that still lists the other half. That is a smaller rule, and makes halves differ from everything else.

**Done when** the place that a person expects is ruled on, and what is taken out and added back stands there, for a body, a pattern and a half.
