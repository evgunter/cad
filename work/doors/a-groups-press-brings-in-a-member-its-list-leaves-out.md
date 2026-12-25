---
id: a-groups-press-brings-in-a-member-its-list-leaves-out
kind: issue
title: Adding to the product brings in a member that the group's list leaves out, once a feature takes another member
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11262
priority: P2
cost: E
---

Found while finishing PR 11039 (a split of each member), demonstrated on a plain pattern and on a split of each member alike, so not of that PR's making.

A pattern of three. A group (a `⊔`) lists the pattern less member 1. Member 2 is then split. "Add to the product" on the pattern rewrites the group's list to the pattern less member 2, and member 2's two halves: member 1, which the list left out, is in it. Without the split the list keeps member 1 out.

**Cause**, by inspection. `AsNow::read` (`crates/viewer/src/group.rs`) replaces an entry a feature took a member of by what the family has become, and `members_of` leaves out only the members that features took. The keys the entry itself left out are not carried over.

**Closes when** the entry that replaces such a one leaves out what the first left out as well as what was taken, with a row; or a ruling says that a press lists every member that is drawn.

**Closed: this is the rule, and it is pinned.** Measured with a shell and a split of another member, and with nothing made: member 1 comes in on an add of itself and on an add of the family clicked whole, and on no other press. The viewer's README says so of the family ("adding it brings in each member that nothing else in the product stands for", so a member that a deleted combine left outside is one press from being back), and the button says "the rest of" it. The press does the same without a feature. `rows_in_lists::a_member_a_group_leaves_out_comes_in_when_it_is_asked_for`.
