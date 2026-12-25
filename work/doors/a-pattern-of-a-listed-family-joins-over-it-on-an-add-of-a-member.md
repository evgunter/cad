---
id: a-pattern-of-a-listed-family-joins-over-it-on-an-add-of-a-member
kind: issue
title: An add of a member that the product shows already puts a pattern of its family over it
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11262
priority: P1
cost: E
---

Measured on main (`1e6f812258`). A placed group in the product lists a pattern of three boxes, and a second pattern repeats it, which no list has. "Add to the product" on a box that is there says "Place the pattern of the pattern into the world and add to the product", and lists the second pattern beside the first: nine boxes, three of them drawn twice in one place. It should be held.

**Cause.** `Group::of` (`crates/viewer/src/group.rs`) took the second pattern for what the family has become, and so for a body that joins, on a press that leaves each member as it is listed.
