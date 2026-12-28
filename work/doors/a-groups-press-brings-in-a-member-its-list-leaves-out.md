---
id: a-groups-press-brings-in-a-member-its-list-leaves-out
kind: issue
title: Adding to the product brings in a member that the group's list leaves out, once a feature takes another member
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found while finishing PR 11039 (a split of each member), demonstrated on a plain pattern and on a split of each member alike, so not of that PR's making.

A pattern of three. A group (a `⊔`) lists the pattern less member 1. Member 2 is then split. "Add to the product" on the pattern rewrites the group's list to the pattern less member 2, and member 2's two halves: member 1, which the list left out, is in it. Without the split the list keeps member 1 out.

**Cause**, by inspection. `AsNow::read` (`crates/viewer/src/group.rs`) replaces an entry a feature took a member of by what the family has become, and `members_of` leaves out only the members that features took. The keys the entry itself left out are not carried over.

**Closes when** the entry that replaces such a one leaves out what the first left out as well as what was taken, with a row; or a ruling says that a press lists every member that is drawn.
