---
id: an-add-of-one-member-beside-a-feature-of-each-drops-that-member
kind: issue
title: An add of one member of a group's family brings in its shell and not the member, where a shell of each was made
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11262
priority: P1
cost: M
---

Measured on main (`1e6f812258`). A pattern of three; a shell of each member; a placed group, not in the product, that lists the pattern. "Add to the product" on member 0 says "… beside Shell, which uses it", and brings in three shells: 1.848 boxes, where member 0 and two shells are 2.232. A list of the three members one by one gave the right answer.

**Cause.** `AsNow::read` (`crates/viewer/src/group.rs`) replaced an entry that splices the family by what was made of each member, the one asked for among them.
